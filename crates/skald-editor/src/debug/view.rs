use super::{
    Debug,
    acts::{self, Aim},
    seen::Inside,
};
use crate::{
    action,
    code::part,
    data::row,
    editor::{Ask, Cx},
    named::Named,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, FontId, Key, Label, Rect, RichText, Role, ScrollArea, Sense, Stroke, TextEdit, Ui, pos2, vec2};
use skald_core::script::debug::{Go, Item, Stop, Why};

const WIDE: f32 = 640.0;

enum Act {
    Turn(String),
    Change(u32, Item),
    Copy(String),
}

pub fn beside(ui: &mut Ui, cx: &mut Cx, all: Rect) -> Rect {
    let Some(stop) = cx.ed.debug.seen.stop.clone() else { return all };
    let line = Stroke::new(1.0, theme::line());
    let (wide, high) = (all.width(), all.height());
    let (code, side) = if wide > WIDE || high < wide * 0.6 {
        let x = all.right() - (wide * 0.36).clamp(260.0, 440.0).min(wide * 0.5);
        ui.painter().vline(x, all.y_range(), line);
        all.split_left_right_at_x(x)
    } else {
        ui.painter().hline(all.x_range(), all.center().y, line);
        all.split_top_bottom_at_y(all.center().y)
    };
    part(ui, side, |ui| {
        head(ui, cx, &stop);
        ScrollArea::vertical().auto_shrink(false).id_salt("stopped").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ask(ui, cx);
            values(ui, cx);
            frames(ui, cx);
        });
    });
    code
}
fn head(ui: &mut Ui, cx: &mut Cx, stop: &Stop) {
    let title = match stop.why {
        Why::Breakpoint => "Stopped at a breakpoint",
        Why::Step => "One step further",
        Why::Pause => "Stopped",
        Why::Error => "Stopped at a mistake",
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let go = format!("Go on  ({})", cx.ed.keys.text_of("play.pause"));
        if widgets::tool(ui, true, false, theme::solid(icons::PLAY).color(theme::good()), &go, 28.0).clicked() {
            cx.ed.ask(Ask::Go(Go::On));
        }
        for id in ["debug.over", "debug.into", "debug.out"] {
            let Some(a) = action::find(id) else { continue };
            let tip = format!("{}  ({})", a.title, cx.ed.keys.text(a));
            if widgets::tool(ui, true, false, theme::icon(a.icon), &tip, 28.0).clicked() {
                cx.ed.run(id);
            }
        }
        ui.add_space(6.0);
        let short = stop.file.rsplit('/').next().unwrap_or_default();
        let text = RichText::new(format!("{title}   {short}:{}", stop.line)).size(12.0).color(theme::weak());
        ui.add(Label::new(text).truncate());
    });
    if !stop.text.is_empty() {
        ui.add(Label::new(RichText::new(&stop.text).size(12.0).color(theme::bad())).wrap());
    }
    ui.add_space(3.0);
}
fn ask(ui: &mut Ui, cx: &mut Cx) {
    let d = &mut cx.ed.debug;
    let field = TextEdit::singleline(&mut d.ask).hint_text("Calculate or change: hp * 2, or hp = 100");
    let field = ui.add(field.desired_width(f32::INFINITY).margin(vec2(8.0, 5.0)));
    field.named(Role::TextInput, "Calculate or change");
    let done = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    if done && !d.ask.trim().is_empty() {
        let text = d.ask.trim().to_string();
        if d.seen.calculate(&text) {
            d.ask.clear();
        }
    }
    match d.seen.said.clone() {
        Some(Ok(item)) => tree(ui, cx, &[item], 0),
        Some(Err(e)) => {
            ui.add(Label::new(RichText::new(e).size(12.0).color(theme::bad())).wrap());
        }
        None => {}
    }
    ui.add_space(4.0);
}
fn values(ui: &mut Ui, cx: &mut Cx) {
    let scopes = cx.ed.debug.seen.scopes.clone();
    tree(ui, cx, &scopes, 0);
    ui.add_space(4.0);
}
fn tree(ui: &mut Ui, cx: &mut Cx, items: &[Item], holder: u32) {
    let mut acts = vec![];
    branch(ui, &mut cx.ed.debug, items, (holder, "", 0), &mut acts);
    for a in acts {
        match a {
            Act::Turn(path) => cx.ed.debug.unfolded.turn(&path),
            Act::Copy(text) => cx.ed.copied = Some(text),
            Act::Change(inside, i) => {
                let now = if i.kind == "vector" { format!("v3{}", i.text) } else { i.text };
                acts::ask(cx, Aim::Value(inside, i.name), &now);
            }
        }
    }
}
fn branch(ui: &mut Ui, d: &mut Debug, items: &[Item], (holder, above, depth): (u32, &str, u32), out: &mut Vec<Act>) {
    for i in items {
        let path = if above.is_empty() { i.name.clone() } else { format!("{above}/{}", i.name) };
        let open = (i.inside > 0).then(|| d.unfolded.has(&path));
        let resp = value(ui, i, depth, open);
        if resp.clicked() && open.is_some() {
            out.push(Act::Turn(path.clone()));
        }
        if holder > 0 {
            if resp.double_clicked() && open.is_none() {
                out.push(Act::Change(holder, i.clone()));
            }
            resp.context_menu(|ui| {
                if ui.button("Change …").clicked() {
                    out.push(Act::Change(holder, i.clone()));
                    ui.close();
                }
                if ui.button("Copy the value").clicked() {
                    out.push(Act::Copy(i.text.clone()));
                    ui.close();
                }
            });
        }
        if open != Some(true) {
            continue;
        }
        let inside: Inside = d.seen.inside(i.inside);
        match &*inside {
            Ok(all) if all.is_empty() => note(ui, depth + 1, "nothing here"),
            Ok(all) => branch(ui, d, all, (i.inside, &path, depth + 1), out),
            Err(e) => note(ui, depth + 1, e),
        }
    }
}
fn left(depth: u32) -> f32 {
    8.0 + depth as f32 * 14.0
}
fn note(ui: &mut Ui, depth: u32, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(left(depth) + 14.0);
        ui.label(theme::small(text).color(theme::faint()));
    });
}
fn value(ui: &mut Ui, i: &Item, depth: u32, open: Option<bool>) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.named(Role::Row, &i.name).holds(&i.text);
    if let Some(open) = open {
        resp.unfolds(open);
    }
    if !ui.is_rect_visible(r) {
        return resp;
    }
    if resp.hovered() {
        ui.painter().rect_filled(r, theme::ROUND, theme::hover());
    }
    let (x, y) = (r.left() + left(depth), r.center().y);
    if let Some(open) = open {
        let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
        ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, caret, FontId::proportional(10.0), theme::weak());
    }
    let scope = i.kind == "scope";
    let ink = if scope { theme::bright() } else { theme::text() };
    let name = widgets::cut(ui, &i.name, 12.5, ink, (r.right() - x) * if scope { 0.9 } else { 0.45 });
    let next = x + 14.0 + name.size().x + 10.0;
    ui.painter().galley(pos2(x + 14.0, y - name.size().y / 2.0), name, ink);
    if i.text.is_empty() {
        return resp;
    }
    let text = widgets::cut(ui, &i.text, 12.5, theme::code(), r.right() - next - 6.0);
    ui.painter().galley(pos2(next, y - text.size().y / 2.0), text, theme::code());
    resp.on_hover_text(format!("{}  ({})\n{}", i.name, i.kind, i.text))
}
fn frames(ui: &mut Ui, cx: &mut Cx) {
    let d = &mut cx.ed.debug;
    let (mut frame, mut course) = (None, None);
    if widgets::section(ui, "Called from", icons::STACK, true, |_| {}) {
        for f in d.seen.frames.iter().filter(|f| f.file != "skald/debug") {
            let short = f.file.strip_prefix("scripts/").unwrap_or(&f.file);
            let text = format!("{}   {short}:{}", f.name, f.line);
            if row(ui, f.id == d.seen.frame, 10.0, "", &text, "").clicked() {
                frame = Some(f.id);
            }
        }
    }
    if d.seen.courses.len() > 1 && widgets::section(ui, "What waits meanwhile", icons::HOURGLASS, false, |_| {}) {
        for c in &d.seen.courses {
            if row(ui, c.id == d.seen.course, 10.0, "", &c.name, "").clicked() {
                course = Some(c.id);
            }
        }
    }
    match (course, frame) {
        (Some(c), _) => d.seen.choose(c),
        (_, Some(f)) => d.seen.look(f),
        _ => return,
    }
    cx.ed.show_frame();
}
