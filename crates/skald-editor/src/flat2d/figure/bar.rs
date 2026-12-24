//! Unter der Bühne: abspielen, anhalten, an eine Stelle springen, langsamer.
use super::read::Doc;
use crate::{
    editor::Cx,
    inspector::slide::Slide,
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};
use skald_core::scene::flat2d::Sheet;

pub const HEIGHT: f32 = 28.0;
const SPEEDS: [f32; 5] = [0.1, 0.25, 0.5, 1.0, 2.0];

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, s: &Sheet) {
    let figs = &mut cx.ed.flat.figs;
    let Some(c) = s.clips.get(figs.run.play.clip) else { return };
    let (len, at) = (c.len(), figs.run.time());
    ui.add_space(1.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(5.0);
        if widgets::mini(ui, icons::SKIP_BACK, "From the start").clicked() {
            let on = figs.run.on;
            figs.run.hold(0.0);
            figs.run.on = on;
        }
        let (icon, tip) = if figs.run.on { (icons::PAUSE, "Hold it here") } else { (icons::PLAY, "Play it") };
        if widgets::mini(ui, icon, tip).clicked() {
            // Angehalten schwingt nichts nach, dann stimmt die Haltung mit den Zahlen überein
            if figs.run.on { figs.run.hold(at) } else { figs.run.on = true }
        }
        let speed = RichText::new(format!("{}×", figs.run.speed)).size(12.0);
        let menu = ui.menu_button(speed, |ui| {
            for v in SPEEDS {
                if ui.selectable_label(figs.run.speed == v, format!("{v}×")).clicked() {
                    figs.run.speed = v;
                    ui.close();
                }
            }
        });
        menu.response.on_hover_text("How fast it plays here. The game does not change");
        let how = match doc.desc.motion.get(&c.name) {
            Some(m) if m.over => "over another motion",
            _ if c.once => "once",
            _ => "loop",
        };
        ui.label(RichText::new(format!("{}  {how}", c.name)).size(11.5).color(theme::WEAK));
        ui.add_space(6.0);
        let slide = Slide { lo: 0.0, hi: len.max(0.001) as f64, log: false, unit: " s" };
        if let Some(t) = slide.ui(ui, &[at as f64]) {
            figs.run.hold(t[0] as f32);
        }
    });
}
