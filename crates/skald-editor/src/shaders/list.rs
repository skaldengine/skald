//! Alle Shader des Spiels und seiner Pakete, nach dem sortiert, was sie zeichnen.
use super::{create, nodes};
use crate::{
    data::row,
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, ScrollArea, Ui, vec2};
use skald_render::Shelf;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

const GROUPS: [(&str, &str); 8] = [
    ("Surfaces", icons::PALETTE),
    ("Decals", icons::STICKER),
    ("Water", icons::WAVES),
    ("Particles and trails", icons::SPARKLE),
    ("Picture and light", icons::FRAME_CORNERS),
    ("With a memory", icons::GRID_FOUR),
    ("For 2D", icons::SQUARE),
    ("To include", icons::PUZZLE_PIECE),
];
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Entry {
    group: usize,
    name: String,
    /// `shaders/rock.slang`, in einem Paket mit dessen Ordner davor
    label: String,
    about: String,
}
#[derive(Default)]
pub struct List {
    /// Stand des Textes und der Prüfung, zu dem `all` gehört
    seen: Option<(u64, usize, Instant)>,
    all: Vec<Entry>,
    broken: HashSet<String>,
    find: String,
}
impl List {
    pub fn scan(&mut self, cx: &Cx, s: &Arc<Shelf>) {
        let p = &cx.ed.docs.p;
        let now = (p.revision(), Arc::as_ptr(s) as usize);
        if self.seen.is_some_and(|o| (o.0, o.1) == now && o.2.elapsed() < Duration::from_secs(2)) {
            return;
        }
        self.seen = Some((now.0, now.1, Instant::now()));
        let mut all: BTreeMap<String, (String, String)> = BTreeMap::new();
        for (n, l, t) in s.all() {
            // Ein zurückgenommener steht noch in der letzten Prüfung
            if !l.starts_with("shaders/") || p.has(l) {
                all.insert(n.into(), (l.into(), p.text(l).unwrap_or_else(|| t.into())));
            }
        }
        // Ein neuer noch nicht
        for f in p.files().filter(|f| p.has(f)) {
            let Some(n) = f.strip_prefix("shaders/").and_then(|f| f.strip_suffix(".slang")) else { continue };
            all.entry(n.into()).or_insert_with(|| (f.into(), p.text(f).unwrap_or_default()));
        }
        let one = |(name, (label, t)): (String, (String, String))| {
            let about = skald_start::shaders::about(&t).to_string();
            Entry { group: group(&t), name, label, about }
        };
        self.all = all.into_iter().map(one).collect();
        self.all.sort();
        self.broken = s.faults().filter_map(|f| f.0.split(':').next()).map(String::from).collect();
    }
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let w = ui.available_width() - 32.0;
            ui.allocate_ui(vec2(w, 26.0), |ui| widgets::search(ui, &mut self.find, "Search the shaders"));
            create::menu(ui, cx);
        });
        ui.add_space(4.0);
        let changed = cx.ed.docs.p.unsaved_files();
        let want = self.find.to_lowercase();
        let hit = |e: &&Entry| e.name.to_lowercase().contains(&want) || e.about.to_lowercase().contains(&want);
        let all: Vec<_> = self.all.iter().filter(hit).collect();
        let (mut open, mut gone) = (None, None);
        ScrollArea::vertical().auto_shrink(false).id_salt("shaders").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for own in all.chunk_by(|a, b| a.group == b.group) {
                let (title, icon) = GROUPS[own[0].group];
                let shown = widgets::section(ui, title, icon, true, |ui| {
                    ui.add_space(6.0);
                    ui.label(theme::small(own.len().to_string()).color(theme::FAINT));
                });
                for e in own.iter().filter(|_| shown) {
                    let more = if changed.contains(&e.label) { "●" } else { "" };
                    let icon = if self.broken.contains(&e.name) { icons::WARNING } else { "" };
                    let r = row(ui, e.name == cx.ed.shaders.name, 24.0, icon, &e.name, more);
                    let r = if e.about.is_empty() { r } else { r.on_hover_text(e.about.as_str()) };
                    if r.clicked() {
                        open = Some(e.name.clone());
                    }
                    if e.label.starts_with("shaders/") && cx.ed.docs.p.has(&e.label) {
                        r.context_menu(|ui| {
                            if ui.button(format!("{}   Delete", icons::TRASH)).clicked() {
                                gone = Some((e.name.clone(), e.label.clone()));
                                ui.close();
                            }
                        });
                    }
                }
                ui.add_space(4.0);
            }
            if all.is_empty() {
                ui.weak(if self.all.is_empty() { "This game has none yet. + makes one" } else { "None is called so" });
            }
        });
        if let Some(n) = open {
            cx.ed.shaders.name = n;
        }
        if let Some((name, file)) = gone {
            let nodes = nodes::file(&name);
            cx.ed.edit(&format!("Delete the shader {name}"), |p| {
                if p.has(&nodes) {
                    p.remove_file(&nodes)?;
                }
                p.remove_file(&file)
            });
        }
    }
    /// In einem schmalen Bereich
    pub fn choose(&self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            let now = cx.ed.shaders.name.clone();
            let shown = if now.is_empty() { "Choose a shader" } else { &now };
            let b = ComboBox::from_id_salt("shader").width(ui.available_width() - 44.0).selected_text(shown);
            let list = b.icon(widgets::caret).height(420.0).show_ui(ui, |ui| {
                for e in &self.all {
                    if ui.selectable_label(e.name == now, e.name.as_str()).clicked() {
                        cx.ed.shaders.name.clone_from(&e.name);
                    }
                }
            });
            crate::named::Named::named(&list.response, egui::Role::ComboBox, "Shader");
            create::menu(ui, cx);
        });
    }
}
/// Nach dem Text, so hat auch einer mit Fehlern seinen Platz
fn group(t: &str) -> usize {
    let has = |all: &[&str]| all.iter().any(|w| t.contains(w));
    match () {
        _ if has(&["void effect("]) => 6,
        _ if has(&["void surface(", "float3 move(", "bool hole("]) => 0,
        _ if has(&["void decal("]) => 1,
        _ if has(&["void water("]) => 2,
        _ if has(&["float4 cell(", "void speck("]) => 5,
        _ if has(&["float4 particle(", "float4 ribbon("]) => 3,
        _ if has(&["float3 screen(", "float3 light(", "float4 ui("]) => 4,
        _ => 7,
    }
}

#[test]
fn every_ready_shader_has_its_place() {
    let of = |n: &str| {
        let t = skald_start::shaders::READY.iter().find(|r| r.0 == n).unwrap().1;
        GROUPS[group(t)].0
    };
    assert_eq!((of("bricks"), of("rune"), of("toon_water")), ("Surfaces", "Decals", "Water"));
    assert_eq!((of("toon"), of("comic"), of("fireflies")), ("Picture and light", "Picture and light", "With a memory"));
    assert_eq!(GROUPS[group("float wave(float x) { return x; }")].0, "To include");
}
