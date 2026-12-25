//! Oben im Panel: die Datei, und welche Figur sie vormacht. Wer eine Figur wählt, bekommt ihre Datei.
use crate::{
    editor::Cx,
    graph::sheet::choose,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, RichText, Ui};

/// Wer welche Datei in `anims/` benutzt
#[derive(Default)]
pub struct Cast {
    /// Stand des Textes und dessen, was davon schon ankam
    seen: Option<(u64, u64)>,
    all: Vec<One>,
}
#[derive(Clone)]
struct One {
    name: String,
    file: String,
    beast: bool,
}
fn read(cx: &mut Cx) {
    let r = cx.ed.stand();
    let Some(l) = cx.live.as_ref().filter(|_| cx.ed.clips.cast.seen != Some(r)) else { return };
    let p = &cx.ed.docs.p;
    let one = |name: &String| {
        let file = format!("characters/{name}.toml");
        // Offene Texte sind neuer als das, was die Welt kennt
        let t: toml::Table = match p.text(&file) {
            Some(t) => toml::from_str(&t).ok()?,
            None => l.a.toml(&file).ok()?,
        };
        let file = t.get("anims")?.as_str()?.to_string();
        Some(One { name: name.clone(), file, beast: t.contains_key("beast") })
    };
    let all = l.a.characters().unwrap_or_default().iter().filter_map(one).collect();
    cx.ed.clips.cast = Cast { seen: Some(r), all };
}
pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        let now = cx.ed.clips.file.clone();
        if let Some(n) = choose(ui, cx, "anims", "toml", &now, "Choose animations") {
            cx.ed.clips = cx.ed.clips.fresh(&n);
        }
        if !now.is_empty() && widgets::mini(ui, icons::PLUS, "New animation").clicked() {
            cx.ed.run("clips.new");
        }
        ui.separator();
        read(cx);
        who(ui, cx);
    });
    ui.add_space(2.0);
}
fn who(ui: &mut Ui, cx: &mut Cx) {
    let k = &mut cx.ed.clips;
    let all = k.cast.all.clone();
    if !all.iter().any(|c| c.name == k.who && c.file == k.file) {
        k.who = all.iter().find(|c| c.file == k.file).map(|c| c.name.clone()).unwrap_or_default();
        k.spot = None;
    }
    k.beast = all.iter().any(|c| c.name == k.who && c.beast);
    if all.is_empty() {
        return;
    }
    ui.label(RichText::new("shown by").size(11.5).color(theme::FAINT));
    let shown = if k.who.is_empty() { "nobody yet" } else { k.who.as_str() };
    let mut new = None;
    let list = ComboBox::from_id_salt("who").width(130.0).selected_text(shown).icon(widgets::caret).show_ui(ui, |ui| {
        for c in &all {
            let own = c.file == k.file;
            let t = if own { c.name.clone() } else { format!("{}  ({})", c.name, c.file) };
            let t = RichText::new(t).color(if own { theme::TEXT } else { theme::WEAK });
            if ui.selectable_label(c.name == k.who, t).clicked() {
                new = Some(c);
            }
        }
    });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, "Shown by");
    if let Some(c) = new {
        if c.file != k.file {
            *k = k.fresh(&c.file);
        }
        (k.who, k.spot) = (c.name.clone(), None);
    }
}
