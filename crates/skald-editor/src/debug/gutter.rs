use super::acts::{self, Aim};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons},
};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Rect, Role, Sense, Stroke, Ui, pos2, vec2};
use skald_core::script::debug::{self, Break};

const DOT: f32 = 4.5;

enum Wish {
    Turn,
    When,
    From,
    Log,
}
#[derive(Default)]
pub struct Gutter {
    on: bool,
    marks: Vec<Break>,
    here: Option<(u32, Color32)>,
    late: bool,
    tip: String,
    wish: Option<(u32, Wish)>,
    pub cursor: Option<usize>,
    pub go: Option<u32>,
}
impl Gutter {
    pub fn of(cx: &mut Cx, file: &str, text: &str) -> Self {
        if !file.ends_with(".luau") {
            return Self::default();
        }
        if cx.ed.debug.marks.follow(file, text) {
            cx.ed.keep_marks();
        }
        let d = &mut cx.ed.debug;
        let color = if d.seen.is_innermost() { theme::accent() } else { theme::link() };
        let line = d.seen.now().filter(|f| f.file == file).map(|f| f.line);
        let go = d.arrive.take_if(|a| a.0 == file).map(|a| a.1);
        let here = line.map(|n| (cx.ed.line_in_text(file, n), color));
        let marks = cx.ed.debug.marks.of(file).to_vec();
        let late = cx.ed.play.on() && !debug::attached();
        let tip = match cx.ed.keys.text_of("debug.mark") {
            key if key.is_empty() => "Stop here".into(),
            key => format!("Stop here  ({key})"),
        };
        Self { on: true, marks, here, late, tip, go, ..Default::default() }
    }
    pub fn row(&mut self, ui: &Ui, id: Id, whole: Rect, wide: f32, n: u32) {
        if !self.on {
            return;
        }
        let edge = whole.with_max_x(whole.left() + wide);
        if let Some((_, color)) = self.here.filter(|h| h.0 == n) {
            ui.painter().rect_filled(whole, 0.0, color.gamma_multiply(0.14));
            let at = pos2(edge.right() - 7.0, edge.center().y);
            ui.painter().text(at, Align2::CENTER_CENTER, icons::CARET_RIGHT, FontId::proportional(13.0), color);
        }
        let mark = self.marks.iter().find(|b| b.line == n);
        let resp =
            ui.interact(edge, id.with(("breakpoint", n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        resp.named(Role::CheckBox, &format!("Breakpoint in line {n}")).on(mark.is_some());
        let at = edge.left_center() + vec2(9.0, 0.0);
        let resp = match mark {
            Some(b) => {
                let color = if b.log.is_some() { theme::agent() } else { theme::bad() };
                if self.late {
                    ui.painter().circle_stroke(at, DOT, Stroke::new(1.5, color));
                } else {
                    ui.painter().circle_filled(at, DOT, color);
                }
                if b.condition.is_some() || b.hits.is_some() {
                    ui.painter().circle_filled(at, 1.7, theme::well());
                }
                resp.on_hover_text(words(b, self.late))
            }
            None if resp.hovered() => {
                ui.painter().circle_filled(at, DOT, theme::bad().gamma_multiply(0.35));
                resp.on_hover_text(&self.tip)
            }
            None => resp,
        };
        if resp.clicked() {
            self.wish = Some((n, Wish::Turn));
        }
        let turn = if mark.is_some() { "Remove the breakpoint" } else { "Set a breakpoint" };
        resp.context_menu(|ui| {
            ui.set_min_width(220.0);
            for (text, wish) in [
                (turn, Wish::Turn),
                ("Stop only when …", Wish::When),
                ("Stop from the nth time on …", Wish::From),
                ("Write instead of stopping …", Wish::Log),
            ] {
                if ui.button(text).clicked() {
                    self.wish = Some((n, wish));
                    ui.close();
                }
            }
        });
    }
    pub fn done(self, cx: &mut Cx, file: &str, text: &str) {
        if let Some(c) = self.cursor.filter(|_| self.on) {
            let above = text.chars().take(c).filter(|c| *c == '\n').count();
            cx.ed.debug.cursor = (file.into(), above as u32 + 1);
        }
        let Some((line, wish)) = self.wish else { return };
        let old = self.marks.into_iter().find(|b| b.line == line).unwrap_or_default();
        let at = |aim: fn(String, u32) -> Aim| aim(file.into(), line);
        match wish {
            Wish::Turn => cx.ed.turn_mark(file, line),
            Wish::When => acts::ask(cx, at(Aim::When), &old.condition.unwrap_or_default()),
            Wish::From => acts::ask(cx, at(Aim::From), &old.hits.map(|n| n.to_string()).unwrap_or_default()),
            Wish::Log => acts::ask(cx, at(Aim::Log), &old.log.unwrap_or_default()),
        }
    }
}
fn words(b: &Break, late: bool) -> String {
    let mut all = vec![];
    if let Some(t) = &b.log {
        all.push(format!("Writes '{t}' and does not stop"));
    }
    if let Some(t) = &b.condition {
        all.push(format!("Only when {t}"));
    }
    if let Some(n) = b.hits {
        all.push(format!("From time {n} on"));
    }
    if late {
        all.push("Counts from the next start of the game".into());
    }
    if all.is_empty() { "The game stops before this line".into() } else { all.join("\n") }
}
