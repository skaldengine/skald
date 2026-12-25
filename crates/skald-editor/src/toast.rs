//! Kurze Hinweise unten rechts, die von selbst verschwinden.
use crate::theme::{self, icons};
use egui::{Align2, Color32, Context, Frame, Id, Margin, Order, Stroke, vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Good,
    Info,
    Bad,
    /// Ein Agent oder ein anderes Programm hat etwas geändert
    Agent,
}
struct Toast {
    tone: Tone,
    text: String,
    left: f32,
}
#[derive(Default)]
pub struct Toasts(Vec<Toast>);

impl Toasts {
    pub fn add(&mut self, tone: Tone, text: impl Into<String>) {
        crate::wake::draw();
        let text = text.into();
        self.0.retain(|t| t.text != text);
        self.0.push(Toast { tone, text, left: if tone == Tone::Bad { 8.0 } else { 3.5 } });
        if self.0.len() > 5 {
            self.0.remove(0);
        }
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn ui(&mut self, ctx: &Context) {
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        let mut y = -38.0;
        for (i, t) in self.0.iter_mut().enumerate().rev() {
            t.left -= dt;
            let k = (t.left / 0.3).clamp(0.0, 1.0);
            let r = egui::Area::new(Id::unique(("toast", i)))
                .anchor(Align2::RIGHT_BOTTOM, vec2(-14.0 + (1.0 - k) * 30.0, y))
                .order(Order::Tooltip)
                .interactable(false)
                .show(ctx, |ui| {
                    ui.set_opacity(k);
                    t.show(ui)
                });
            y -= r.response.rect.height() + 8.0;
        }
        self.0.retain(|t| t.left > 0.0);
        if !self.0.is_empty() {
            ctx.request_repaint();
        }
    }
}
impl Toast {
    fn look(&self) -> (Color32, &'static str) {
        match self.tone {
            Tone::Good => (theme::GOOD, icons::CHECK_CIRCLE),
            Tone::Info => (theme::ACCENT, icons::INFO),
            Tone::Bad => (theme::BAD, icons::WARNING),
            Tone::Agent => (theme::AGENT, icons::ROBOT),
        }
    }
    fn show(&self, ui: &mut egui::Ui) {
        let (color, icon) = self.look();
        let s = &ui.visuals().popup_shadow;
        let f = Frame::new().fill(theme::POPUP).corner_radius(7).inner_margin(Margin::symmetric(12, 8)).shadow(*s);
        f.stroke(Stroke::new(1.0, color.gamma_multiply(0.45))).show(ui, |ui| {
            ui.set_max_width(440.0);
            ui.horizontal(|ui| {
                ui.label(theme::solid(icon).color(color));
                ui.label(&self.text);
            });
        });
    }
}
