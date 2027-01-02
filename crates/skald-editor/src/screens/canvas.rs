use super::{
    free::{self, Spot},
    grip::{self, Aim, Grip, Hold},
    shot::{Shown, path, place},
    tree, trial,
};
use crate::{
    editor::Cx,
    flat2d::table::Screen as Glass,
    named::Named,
    theme::{self, icons},
};
use egui::{
    Align2, Color32, CursorIcon, FontId, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    pos2, vec2,
};
use skald_screen::Kind;

const NOTES: usize = 3;
const REACH: f32 = 7.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Shown) {
    let area = ui.available_rect_before_wrap();
    let (area, below) = area.split_top_bottom_at_y(area.bottom() - s.notes.len().min(NOTES) as f32 * 18.0);
    let r = ui.interact(area, ui.scope_id().with("picture"), Sense::click_and_drag());
    r.named(egui::Role::Canvas, "Picture of the screen");
    let whole = Rect::from_min_size(Pos2::ZERO, vec2(s.frame.size.units() as f32, 1080.0));
    let pans = r.dragged_by(PointerButton::Middle) || r.dragged_by(PointerButton::Secondary);
    let own = &mut cx.ed.screens;
    let shown = own.near.frame(whole, &s.frame.blocks, own.grip.is_none() && !own.trying);
    let v = own.view.with(ui, &r, shown, pans);
    let g = ui.painter_at(area);
    g.rect_filled(area, 0.0, theme::gap());
    let bright = cx.ed.screens.bright;
    if let Some(l) = &cx.live
        && let Some((id, rect)) = cx.ed.screens.shot.picture(ui.ctx(), l.a, s, v.rect(whole), area, bright)
    {
        g.image(id, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    g.rect_stroke(v.rect(whole), 0.0, Stroke::new(1.0, theme::edge()), StrokeKind::Outside);
    marks(ui, &g, s, &v, area);
    if cx.ed.screens.trying {
        trial::ui(ui, cx, s, &r, &v);
        return notes(ui, cx, s, below);
    }
    let over = r.hover_pos().and_then(|m| hit(s, v.back(m)));
    hands(ui, cx, s, &r, &v, over.as_deref());
    if let Some(name) = over.filter(|_| cx.ed.screens.grip.is_none()) {
        outline(&g, s, &v, &name, Stroke::new(1.0, theme::link()));
    }
    chosen(ui, &g, cx, s, &v);
    dragged(ui, &g, cx, s, &v);
    free::hint(ui, cx, s, &v, area);
    r.context_menu(|ui| tree::menu(ui, cx));
    notes(ui, cx, s, below);
}

pub fn hit(s: &Shown, at: Pos2) -> Option<String> {
    let all = &s.frame.blocks;
    let inside = |r: &Option<[f64; 4]>| r.is_some_and(|r| place(r).contains(at));
    let found = all.iter().rposition(|p| !p.hidden && inside(&p.rect) && (p.clip.is_none() || inside(&p.clip)))?;
    let mut at = found;
    while all[at].id.is_empty() {
        at = all[at].up?;
    }
    let mut name = path(&all[at].id);
    while s.screen.find(&name).is_none() {
        name = name.rsplit_once('/')?.0.to_string();
    }
    Some(name)
}
fn rects<'a>(s: &'a Shown, name: &'a str) -> impl Iterator<Item = Rect> + 'a {
    s.frame.blocks.iter().filter(move |p| !p.id.is_empty() && path(&p.id) == name).filter_map(|p| p.rect.map(place))
}
fn outline(g: &Painter, s: &Shown, v: &Glass, name: &str, line: Stroke) {
    for r in rects(s, name) {
        g.rect_stroke(v.rect(r), 0.0, line, StrokeKind::Outside);
    }
}
fn marks(ui: &mut Ui, g: &Painter, s: &Shown, v: &Glass, area: Rect) {
    for (i, p) in s.frame.blocks.iter().enumerate().filter(|(_, p)| !p.id.is_empty()) {
        let Some(r) = p.rect.map(|r| v.rect(place(r))) else { continue };
        let Some(b) = s.screen.find(&path(&p.id)).map(|b| &s.screen.blocks[b]) else { continue };
        if matches!(b.kind, Kind::Custom | Kind::Slot) {
            g.rect_stroke(r, 2.0, Stroke::new(1.0, theme::accent_dim()), StrokeKind::Inside);
            let name = b.values.get("draw").or(b.values.get("make")).and_then(|v| v.as_str()).unwrap_or(b.last());
            let text = format!("{} {name}", icons::CODE);
            g.with_clip_rect(r).text(
                r.center(),
                Align2::CENTER_CENTER,
                text,
                FontId::proportional(12.0),
                theme::accent(),
            );
        }
        if !p.hidden && area.contains(r.center()) {
            let one = ui.interact(r.intersect(area), ui.scope_id().with(("block", i)), Sense::hover());
            one.named(egui::Role::GraphicsSymbol, &p.id);
            let own = |c: &&skald_screen::Placed| c.up == Some(i) && c.id.is_empty() && c.text.is_some();
            let within = || s.frame.blocks.iter().find(own)?.text.as_ref();
            if let Some(text) = p.text.as_ref().or_else(within) {
                one.holds(text);
            }
        }
    }
}
fn kept(tag: Rect, room: Rect) -> Rect {
    let to = |now: f32, size: f32, from: f32, end: f32| now.min(end - size).max(from);
    let x = to(tag.left(), tag.width(), room.left(), room.right());
    Rect::from_min_size(pos2(x, to(tag.top(), tag.height(), room.top(), room.bottom())), tag.size())
}
fn chosen(ui: &Ui, g: &Painter, cx: &Cx, s: &Shown, v: &Glass) {
    let Some(name) = cx.ed.screens.pick.as_deref() else { return };
    outline(g, s, v, name, Stroke::new(1.5, theme::accent()));
    let Some(r) = rects(s, name).next() else { return };
    let at = v.rect(r);
    for (p, says) in
        [(at.right_center(), "Right edge"), (at.center_bottom(), "Lower edge"), (at.right_bottom(), "Corner")]
    {
        let dot = Rect::from_center_size(p, vec2(6.0, 6.0));
        g.rect_filled(dot, 1.0, theme::accent());
        if g.clip_rect().contains(p) {
            let one = ui.interact(dot, ui.scope_id().with(says), Sense::hover());
            one.named(egui::Role::GraphicsSymbol, says);
        }
    }
    let text = format!("{}  {:.0} × {:.0}", name.rsplit('/').next().unwrap_or(name), r.width(), r.height());
    let line = g.layout_no_wrap(text, FontId::proportional(11.0), theme::on_accent());
    let tag = Rect::from_min_size(at.left_top() - vec2(0.0, line.size().y + 5.0), line.size() + vec2(8.0, 3.0));
    let tag = kept(tag, g.clip_rect());
    g.rect_filled(tag, 2.0, theme::accent());
    g.galley(tag.min + vec2(4.0, 1.5), line, theme::on_accent());
}
fn side(cx: &Cx, s: &Shown, v: &Glass, at: Pos2) -> Option<(Hold, Rect)> {
    let rect = rects(s, cx.ed.screens.pick.as_deref()?).next()?;
    let r = v.rect(rect);
    let near = |p: Pos2| p.distance(at) <= REACH;
    let hold = |wide, high| Some((Hold::Side { wide, high }, rect));
    match () {
        _ if near(r.right_bottom()) => hold(true, true),
        _ if near(r.right_center()) => hold(true, false),
        _ if near(r.center_bottom()) => hold(false, true),
        _ => None,
    }
}
fn hands(ui: &Ui, cx: &mut Cx, s: &Shown, r: &Response, v: &Glass, over: Option<&str>) {
    if let Some((hold, _)) = r.hover_pos().and_then(|m| side(cx, s, v, m)) {
        ui.ctx().set_cursor_icon(match hold {
            Hold::Side { wide: true, high: false } => CursorIcon::ResizeHorizontal,
            Hold::Side { wide: false, high: true } => CursorIcon::ResizeVertical,
            _ => CursorIcon::ResizeNwSe,
        });
    }
    if r.clicked() || r.secondary_clicked() || r.drag_started() {
        cx.ed.screens.hint = None;
    }
    if r.clicked() || r.secondary_clicked() {
        cx.ed.screens.go(over.map(String::from));
    }
    let start = ui.input(|i| i.pointer.press_origin());
    if let Some(start) = start.filter(|_| r.drag_started_by(PointerButton::Primary)) {
        let at = v.back(start);
        let grip = match side(cx, s, v, start) {
            Some((hold, rect)) => cx.ed.screens.pick.clone().map(|b| (b, hold, rect)),
            None => hit(s, at).map(|under| {
                let own = cx.ed.screens.pick.clone().filter(|p| under.starts_with(&format!("{p}/")));
                let block = own.unwrap_or(under);
                let rect = rects(s, &block).find(|r| r.contains(at)).unwrap_or(Rect::NOTHING);
                (block, Hold::Body, rect)
            }),
        };
        if let Some((block, hold, rect)) = grip {
            cx.ed.screens.go(Some(block.clone()));
            ui.memory_mut(|m| m.stop_text_input());
            cx.ed.screens.grip = Some(Grip { block, hold, rect, start: at });
        }
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        (cx.ed.screens.grip, cx.ed.screens.hint) = (None, None);
    }
    if r.drag_stopped_by(PointerButton::Primary)
        && let (Some(grip), Some(now)) = (cx.ed.screens.grip.take(), r.interact_pointer_pos())
    {
        let now = v.back(now);
        let stuck = grip.hold == Hold::Body && matches!(grip.aim(s, now), None | Some(Aim::Line { .. }));
        grip::drop_it(cx, s, &grip, now);
        cx.ed.screens.hint = cx.ed.screens.pick.clone().filter(|_| stuck);
    }
}
fn dragged(ui: &Ui, g: &Painter, cx: &Cx, s: &Shown, v: &Glass) {
    let Some(grip) = &cx.ed.screens.grip else { return };
    let Some(now) = ui.input(|i| i.pointer.latest_pos()).map(|p| v.back(p)) else { return };
    let ghost = v.rect(grip.ghost(now));
    g.rect(ghost, 0.0, theme::accent().gamma_multiply(0.12), Stroke::new(1.0, theme::accent()), StrokeKind::Inside);
    let text = match grip.aim(s, now) {
        Some(Aim::Line { up, mark, .. }) => {
            outline(g, s, v, &up, Stroke::new(1.0, theme::good()));
            g.line_segment(mark.map(|p| v.at(p)), Stroke::new(2.5, theme::good()));
            return;
        }
        Some(Aim::Free { up, at }) => {
            outline(g, s, v, &up, Stroke::new(1.0, theme::good()));
            format!("left {}  top {}", at[0], at[1])
        }
        Some(Aim::Spot(Spot { anchor, at: [x, y] })) => format!("{anchor}  x {x}  y {y}"),
        Some(Aim::Screen([x, y])) => format!("x {x}  y {y}"),
        Some(Aim::Size([w, h])) => {
            let of = |v: Option<f32>, name: &str| v.map(|v| format!("{name} {v}")).unwrap_or_default();
            format!("{}  {}", of(w, "w"), of(h, "h")).trim().to_string()
        }
        None => return,
    };
    let line = g.layout_no_wrap(text, FontId::proportional(11.5), theme::bright());
    let at = kept(Rect::from_min_size(ghost.right_bottom() + vec2(6.0, 4.0), line.size()), g.clip_rect());
    g.galley(at.min, line, theme::bright());
}
fn notes(ui: &mut Ui, cx: &mut Cx, s: &Shown, area: Rect) {
    for (i, note) in s.notes.iter().take(NOTES).enumerate() {
        let row = Rect::from_min_size(area.min + vec2(0.0, i as f32 * 18.0), vec2(area.width(), 18.0));
        let r = ui.interact(row, ui.scope_id().with(("note", i)), Sense::click());
        r.named(egui::Role::Row, &note.text);
        let more = s.notes.len() - NOTES.min(s.notes.len());
        let more = if i + 1 == NOTES && more > 0 { format!("  and {more} more") } else { String::new() };
        let text = format!("{}  {}{more}", icons::WARNING, note.text);
        let line = theme::widgets::cut(ui, &text, 11.5, theme::warn(), row.width() - 12.0);
        ui.painter().rect_filled(row, 0.0, if r.hovered() { theme::hover() } else { theme::panel() });
        ui.painter().galley(row.min + vec2(6.0, 2.0), line, theme::warn());
        if r.clicked() {
            cx.ed.screens.go(note.block.clone());
        }
        r.on_hover_text(&note.text);
    }
}

#[test]
fn the_name_of_a_block_stays_in_the_picture() {
    let room = Rect::from_min_max(pos2(10.0, 20.0), pos2(210.0, 120.0));
    let at = |x, y| kept(Rect::from_min_size(pos2(x, y), vec2(60.0, 14.0)), room).min;
    assert_eq!(at(50.0, 50.0), pos2(50.0, 50.0));
    assert_eq!((at(190.0, 4.0), at(-30.0, 118.0)), (pos2(150.0, 20.0), pos2(10.0, 106.0)));
    let long = Rect::from_min_size(pos2(90.0, 40.0), vec2(300.0, 14.0));
    assert_eq!(kept(long, room).min, pos2(10.0, 40.0));
}
