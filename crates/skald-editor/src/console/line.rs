//! Eingabezeile der Konsole: Luau in der Welt, die gerade zu sehen ist.
use crate::{
    editor::Cx,
    log::{Level, Line, Origin},
    theme::{self, icons},
};
use egui::{FontId, Frame, Key, Margin, RichText, Stroke, TextEdit, Ui};
use std::time::SystemTime;

#[derive(Default)]
pub struct Input {
    text: String,
    /// Früheres, mit den Pfeiltasten erreichbar
    past: Vec<String>,
    at: usize,
}
impl Input {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let f = Frame::new().fill(theme::WELL).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(4);
        f.outer_margin(Margin { left: 8, right: 8, top: 2, bottom: 5 }).inner_margin(Margin::symmetric(7, 2)).show(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icons::CARET_RIGHT).color(theme::ACCENT_DIM));
                    let e = TextEdit::singleline(&mut self.text).frame(Frame::NONE).font(FontId::monospace(12.0));
                    let hint = "Luau, for example: return world:find('hero').pos";
                    let r = ui.add(e.hint_text(hint).align(egui::Align2::LEFT_CENTER).desired_width(f32::INFINITY));
                    if r.has_focus() {
                        let step =
                            ui.input(|i| i.key_pressed(Key::ArrowDown) as i32 - i.key_pressed(Key::ArrowUp) as i32);
                        self.older(step);
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.text.trim().is_empty() {
                        let code = std::mem::take(&mut self.text);
                        run(cx, &code);
                        self.past.retain(|p| *p != code);
                        self.past.push(code);
                        self.at = self.past.len();
                        r.request_focus();
                    }
                });
            },
        );
    }
    fn older(&mut self, by: i32) {
        if by == 0 || self.past.is_empty() {
            return;
        }
        self.at = (self.at as i32 + by).clamp(0, self.past.len() as i32) as usize;
        self.text = self.past.get(self.at).cloned().unwrap_or_default();
    }
}
/// `1 + 1` geht auch ohne `return`
fn run(cx: &mut Cx, code: &str) {
    let Some(l) = &mut cx.live else { return };
    let r = l.game.eval(&format!("return {code}")).or_else(|_| l.game.eval(code));
    let (level, text) = match r {
        Ok(t) if t.is_empty() || t == "null" || t == "nil" => (Level::Info, format!("> {code}")),
        Ok(t) => (Level::Info, format!("> {code}   {t}")),
        Err(e) => (Level::Error, format!("{e:#}")),
    };
    cx.ed.log.push(Line { level, text, at: SystemTime::now(), times: 1, who: Origin::You });
}
