mod album;
pub use album::Album;

use crate::named::Named;
use crate::{
    editor::Cx,
    library::deed,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{
    Align2, Button, Color32, CornerRadius, FontId, Frame, Margin, Rect, Response, RichText, ScrollArea, Sense, Stroke,
    TextureHandle, Ui, pos2, vec2,
};
use skald_edit::actions::{Author, Who};

pub const PANEL: PanelInfo = PanelInfo {
    id: "history",
    title: "History",
    icon: icons::CLOCK_COUNTER_CLOCKWISE,
    help: "Every step so far, and what others changed at the same time",
    home: Home::Left,
    actions: &[],
    make: || Box::new(History),
};
const HIGH: f32 = 38.0;

struct History;
impl Panel for History {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        conflicts(ui, cx);
        let (list, at) = cx.ed.docs.p.steps();
        let all_by = cx.ed.docs.p.authors();
        if list.is_empty() {
            let more = "Everything you change appears here. A click goes back to that moment";
            return widgets::empty(ui, icons::CLOCK_COUNTER_CLOCKWISE, "No steps yet", more);
        }
        let ids = cx.ed.docs.p.step_ids();
        let moved: Vec<bool> = ids.iter().map(|step| deed::moves(cx, *step).is_some()).collect();
        let (mut go, mut back) = (None, None);
        ui.spacing_mut().item_spacing.y = 0.0;
        let n = list.len() + 1;
        let area = ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true);
        area.show_rows(ui, HIGH, n, |ui, range| {
            for i in range {
                let text = if i == 0 { "Opened" } else { list[i - 1].0 };
                let by = i.checked_sub(1).map(|i| &all_by[i]).filter(|by| by.kind != Who::Human);
                let picture = cx.ed.album.get(ui.ctx(), if i == 0 { 0 } else { ids[i - 1] });
                let resp = row(ui, text, by, [i, at, n], picture);
                if resp.clicked() {
                    go = Some(i);
                }
                if let Some(by) = i.checked_sub(1).filter(|_| i <= at).map(|i| &all_by[i]) {
                    resp.context_menu(|ui| back = menu(ui, by, ids[i - 1], moved[i - 1]).or(back.take()));
                }
            }
        });
        if let Some(back) = back {
            let all = cx.ed.docs.p.foreign_where(|nr, by| match &back {
                Back::Step(step) => nr == *step,
                Back::Task(of) => by == of,
            });
            crate::review::step_back(cx, all);
        }
        if let Some(to) = go {
            if let Err(e) = crate::naming::turn(cx, to > at, to.abs_diff(at)) {
                cx.ed.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
            }
        }
    }
}
enum Back {
    Step(u64),
    Task(Author),
}
fn menu(ui: &mut Ui, by: &Author, step: u64, moved: bool) -> Option<Back> {
    let mut back = None;
    let one = ui.add_enabled(!moved, Button::new(format!("{}   Take back", icons::ARROW_U_UP_LEFT)));
    let one = one.on_hover_text("Only what this step changed goes back. What came after it stays");
    if one.on_disabled_hover_text("Files that moved come back with undo").clicked() {
        back = Some(Back::Step(step));
        ui.close();
    }
    if let Some(task) = &by.task
        && ui.button(format!("{}   Take back all of: {task}", icons::ARROW_U_UP_LEFT)).clicked()
    {
        back = Some(Back::Task(by.clone()));
        ui.close();
    }
    back
}
fn row(
    ui: &mut Ui,
    text: &str,
    by: Option<&Author>,
    [i, at, n]: [usize; 3],
    picture: Option<TextureHandle>,
) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    resp.named(egui::Role::Row, text).on(i == at);
    if let Some(by) = by {
        resp.by(by);
    }
    let g = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let fill = match (i == at, resp.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, fill);
    let mid = r.left_center() + vec2(17.0, 0.0);
    let done = i <= at;
    let rail = |on: bool| Stroke::new(1.5, if on { theme::ACCENT_DIM } else { theme::LINE });
    if i > 0 {
        g.vline(mid.x, r.top()..=mid.y, rail(done));
    }
    if i + 1 < n {
        g.vline(mid.x, mid.y..=r.bottom(), rail(i < at));
    }
    let dot = match (by.is_some(), done) {
        (true, _) => theme::AGENT,
        (_, true) => theme::ACCENT,
        _ => theme::EDGE,
    };
    g.circle(mid, if i == at { 5.0 } else { 3.5 }, dot, Stroke::new(1.5, theme::PANEL));
    let ink = match (i == at, done) {
        (true, _) => theme::BRIGHT,
        (_, true) => theme::TEXT,
        _ => theme::FAINT,
    };
    let frame = Rect::from_min_size(pos2(mid.x + 13.0, r.top() + 3.0), vec2(57.0, HIGH - 6.0));
    g.rect_filled(frame, 3.0, theme::WELL);
    if let Some(p) = &picture {
        crate::pictures::cover_round(ui, p, frame, CornerRadius::same(3));
    }
    g.text(mid + vec2(78.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(12.5), ink);
    if let Some(by) = by {
        let at = r.right_center() - vec2(12.0, 0.0);
        g.text(at, Align2::CENTER_CENTER, icons::ROBOT, FontId::proportional(13.0), theme::AGENT);
        let name = widgets::cut(ui, by.title(), 11.0, theme::AGENT, 110.0);
        let back = Rect::from_min_size(at - vec2(name.size().x + 14.0, 10.0), vec2(name.size().x + 6.0, 20.0));
        g.rect_filled(back, 0.0, if fill == Color32::TRANSPARENT { theme::PANEL } else { fill });
        g.galley(back.min + vec2(3.0, 10.0 - name.size().y / 2.0), name, theme::AGENT);
    }
    let resp = match picture {
        Some(p) => resp.on_hover_ui(|ui| drop(ui.image((p.id(), p.resolution_vec2() * 1.6)))),
        None => resp,
    };
    let tip = match by.map(|by| (by.title(), &by.task)) {
        Some((who, Some(task))) => format!("{who} did this for: {task}. A right click takes it back"),
        Some((who, None)) => format!("{who} did this. A right click takes it back"),
        None => text.into(),
    };
    resp.on_hover_text(tip)
}
fn conflicts(ui: &mut Ui, cx: &mut Cx) {
    let all = cx.ed.docs.p.conflicts().to_vec();
    let mut settle = vec![];
    if all.len() > 1 {
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(theme::strong(format!("{} conflicts", all.len())));
            for (text, theirs) in [("Keep all mine", false), ("Take all theirs", true)] {
                if ui.button(text).clicked() {
                    settle = all.iter().map(|c| (c.thing, theirs)).collect();
                }
            }
        });
    }
    for c in all.iter().take(4) {
        let f = Frame::new().fill(theme::BAD.gamma_multiply(0.10)).inner_margin(Margin::same(9)).corner_radius(6);
        f.outer_margin(Margin::same(6)).stroke(Stroke::new(1.0, theme::BAD.gamma_multiply(0.5))).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let name = cx.ed.docs.name(c.thing.into());
            ui.label(theme::strong(format!("{}  {name} was changed on both sides", icons::WARNING)));
            let what = match (&c.theirs, c.keys.is_empty()) {
                (None, _) => "deleted there, changed here".into(),
                (_, true) => "changed there, deleted here".into(),
                _ => c.keys.join(", "),
            };
            ui.label(RichText::new(format!("{}: {what}", c.file)).size(11.5).color(theme::WEAK));
            ui.horizontal(|ui| {
                if ui.button("Keep mine").clicked() {
                    settle.push((c.thing, false));
                }
                if ui.button("Take theirs").clicked() {
                    settle.push((c.thing, true));
                }
            });
        });
    }
    for (t, theirs) in settle {
        if let Err(e) = cx.ed.docs.p.settle(t, theirs) {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
    }
}
