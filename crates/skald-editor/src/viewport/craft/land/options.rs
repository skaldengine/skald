//! Einstellungen des Pinsels für Landschaften, links über dem Bild.
use super::Mode;
use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{Button, ComboBox, RichText, Slider, Ui, vec2};
use skald_core::land::Country;

const MODES: [(Mode, &str, &str); 5] = [
    (Mode::Raise, icons::MOUNTAINS, "Raise and dig"),
    (Mode::Flatten, icons::STACK_SIMPLE, "Even out"),
    (Mode::Smooth, icons::WAVES, "Smooth"),
    (Mode::Paint, icons::PAINT_BUCKET, "Paint a ground"),
    (Mode::Plants, icons::PLANT, "Growth"),
];

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let wide = ui.available_width();
    for (m, icon, name) in MODES {
        let on = cx.ed.look.craft.land.mode == m;
        if ui.add(Button::selectable(on, format!("{icon}   {name}")).min_size(vec2(wide, 24.0))).clicked() {
            cx.ed.look.craft.land.mode = m;
        }
    }
    ui.add_space(4.0);
    ui.spacing_mut().slider_width = 92.0;
    let mode = cx.ed.look.craft.land.mode;
    match mode {
        Mode::Paint => {
            let list = cx.ed.docs.list();
            let of = list.iter().filter(|i| crate::beside::land(i) && i.key == "ground");
            let names: Vec<String> = of.map(|i| i.name.clone()).collect();
            let s = &mut cx.ed.look.craft.land;
            // Ein anderes Land hat andere Böden
            if !names.contains(&s.ground) {
                s.ground = names.last().cloned().unwrap_or_default();
            }
            choose(ui, "land_ground", &mut s.ground, &names, "This land has no [[ground]] yet");
        }
        Mode::Plants => {
            let mut names = plants(cx);
            let s = &mut cx.ed.look.craft.land;
            if !names.contains(&s.kind) {
                s.kind.clear();
            }
            names.insert(0, String::new());
            choose(ui, "land_kind", &mut s.kind, &names, "All that grows");
        }
        _ => {}
    }
    let s = &mut cx.ed.look.craft.land;
    ui.add(Slider::new(&mut s.radius, 0.5..=400.0).logarithmic(true).text("Radius").suffix(" m").max_decimals(1));
    match mode {
        Mode::Raise => {
            ui.add(Slider::new(&mut s.height, 0.05..=100.0).logarithmic(true).text("Height").suffix(" m"))
                .on_hover_text("What one stroke raises. Holding still goes on raising");
        }
        Mode::Plants => {
            ui.add(Slider::new(&mut s.much, 0.0..=2.0).text("Amount").suffix("×").max_decimals(2))
                .on_hover_text("0 clears the place, 1 is what the land says, 2 twice as much");
        }
        _ => {
            ui.add(Slider::new(&mut s.power, 0.05..=1.0).text("Strength").max_decimals(2));
        }
    }
    ui.add_space(2.0);
    let t = "The land is computed again when you let go. Every stroke is a line per dab in the file of the land.";
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
}
fn choose(ui: &mut Ui, id: &str, now: &mut String, all: &[String], none: &str) {
    let shown = |n: &str| if n.is_empty() { none.to_string() } else { n.to_string() };
    let b = ComboBox::from_id_salt(id).width(ui.available_width() - 8.0).selected_text(shown(now));
    let list = b.icon(widgets::caret).show_ui(ui, |ui| {
        for n in all {
            if ui.selectable_label(n == now, shown(n)).clicked() {
                now.clone_from(n);
            }
        }
    });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, none);
    ui.add_space(4.0);
}
/// Alles, was in diesem Land wächst
fn plants(cx: &Cx) -> Vec<String> {
    let Some(l) = &cx.live else { return vec![] };
    let c = l.game.world.borrow().height.as_ref().and_then(|h| h.soil::<Country>());
    let mut all: Vec<String> = c.iter().flat_map(|c| &c.flora.kinds).map(|k| k.desc.name.clone()).collect();
    all.sort();
    all.dedup();
    all
}
