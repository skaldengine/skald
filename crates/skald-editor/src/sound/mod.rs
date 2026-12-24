//! Klang: das Mischpult und die Regeln einzelner Klänge aus `sound.toml`, und was in dieser Szene zu hören ist.
mod mixer;
mod place;
mod rules;
pub mod stock;

use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use anyhow::Result;
use egui::{Rect, RichText, Ui, UiBuilder, vec2};
use serde_json::{Value, json};
use skald_edit::{Project, ThingId};

pub const PANEL: PanelInfo = PanelInfo {
    id: "sound",
    title: "Sound",
    icon: icons::SPEAKER_HIGH,
    help: "Mixer with levels, rules for single sounds, and what can be heard in this scene",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("sound.bus", "New mixer channel …", "", |cx| {
        let hint = "Sounds are sent to it with bus = \"name\". It runs into effects, you can change that";
        cx.ed.prompt = Some(Prompt::new("New mixer channel", hint, "", mixer::create));
    })
    .icon(icons::FADERS)
    .menu("Create"),
    Action::new("sound.new", "New sound from stock …", "", stock::show).icon(icons::SPEAKER_HIGH).menu("Create"),
];
/// Hierhin kommt, was noch in keiner Datei steht
const FILE: &str = "sound.toml";

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tab {
    #[default]
    Mixer,
    Sounds,
    Scene,
}
#[derive(Default)]
pub struct Sound {
    pub tab: Tab,
    /// Kanal des Mischpults
    pub bus: String,
    /// Klang, dessen Regeln zu sehen sind
    pub sound: String,
    /// Eintrag der Szene: Liste und Nummer
    pub at: Option<(&'static str, usize)>,
    find: String,
    /// Was gerade zu hören ist, siehe `skald sound`. Kommt nur, solange der Bereich zu sehen ist
    pub now: Option<Value>,
    seen: Option<std::time::Instant>,
    /// Klänge vom Lager
    pub stock: stock::Desk,
}
impl Sound {
    pub fn wants(&self) -> bool {
        self.seen.is_some_and(|t| t.elapsed().as_millis() < 300)
    }
}

/// Alle Dateien, die zusammen `sound.toml` sind
fn files(cx: &mut Cx) -> Vec<String> {
    let mut v = vec![FILE.to_string()];
    match &cx.live {
        Some(l) => v.extend(l.a.list("sound", "toml").into_iter().map(|n| format!("sound/{n}.toml"))),
        // Bevor das Spiel geladen ist: Sonst käme ein Kanal doppelt in die Dateien
        None => {
            let dir = cx.ed.root.game(&cx.ed.game).join("sound");
            let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.file_name());
            let mut all: Vec<String> = all.filter_map(|f| f.into_string().ok()).collect();
            all.retain(|f| f.ends_with(".toml"));
            all.sort();
            v.extend(all.into_iter().map(|f| format!("sound/{f}")));
        }
    }
    v.retain(|f| cx.ed.docs.p.open(f).is_ok());
    v
}
/// Tabelle `[kind.name]`: in welchem Stück Text sie steht
fn find(p: &Project, files: &[String], kind: &str, name: &str) -> Option<ThingId> {
    let all = files.iter().flat_map(|f| p.list(f)).filter(|i| i.key == kind);
    all.map(|i| i.id).find(|i| p.values(*i).is_some_and(|v| v.get(name).is_some()))
}
/// Einen Wert in `[kind.name]` setzen, notfalls mit neuer Tabelle
fn set(p: &mut Project, files: &[String], kind: &str, name: &str, key: &str, v: Value) -> Result<()> {
    let have = find(p, files, kind, name).or_else(|| p.table(FILE, kind));
    match have {
        Some(i) => p.set(i, &format!("{}.{key}", quoted(name)), v),
        None => {
            p.open_or_create(FILE)?;
            p.add_table(FILE, kind, false, json!({ name: { key: v } })).map(drop)
        }
    }
}
/// `synth:wind` hat einen Doppelpunkt, andere Namen vielleicht einen Punkt
fn quoted(name: &str) -> String {
    let plain = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if plain { name.into() } else { format!("\"{name}\"") }
}
/// Liste links, Angaben rechts
fn list(ui: &Ui, part: f32) -> (Rect, Rect) {
    let all = ui.available_rect_before_wrap();
    let (a, b) = all.split_left_right_at_x(all.right() - (all.width() * part).clamp(230.0, 440.0));
    ui.painter().vline(b.left(), all.y_range(), egui::Stroke::new(1.0, theme::LINE));
    (a, b.shrink2(vec2(6.0, 4.0)))
}
fn within(ui: &mut Ui, r: Rect, f: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r), f);
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        cx.ed.sound.seen = Some(std::time::Instant::now());
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            for (t, n) in [(Tab::Mixer, "Mixer"), (Tab::Sounds, "Sounds"), (Tab::Scene, "In this scene")] {
                ui.selectable_value(&mut cx.ed.sound.tab, t, n);
            }
            ui.separator();
            match cx.ed.sound.tab {
                Tab::Mixer => {
                    if widgets::mini(ui, icons::PLUS, "New mixer channel").clicked() {
                        cx.ed.run("sound.bus");
                    }
                    loudness(ui, cx);
                }
                Tab::Sounds => {
                    ui.allocate_ui(vec2(220.0, 24.0), |ui| widgets::search(ui, &mut cx.ed.sound.find, "Search"));
                    if widgets::mini(ui, icons::PLUS, "New sound from stock").clicked() {
                        cx.ed.run("sound.new");
                    }
                }
                Tab::Scene => place::bar(ui, cx),
            }
        });
        ui.add_space(3.0);
        match cx.ed.sound.tab {
            Tab::Mixer => mixer::ui(ui, cx),
            Tab::Sounds => rules::ui(ui, cx),
            Tab::Scene => place::ui(ui, cx),
        }
    }
}
fn loudness(ui: &mut Ui, cx: &mut Cx) {
    let t = match &cx.ed.sound.now {
        Some(v) => {
            let l = &v["loudness"];
            let n = |k: &str| l[k].as_f64().filter(|x| *x > -90.0).map_or("–".into(), |x| format!("{x:.1}"));
            let voices = v["voices"]["heard"].as_u64().unwrap_or(0);
            format!("{} LUFS now, {} over all, peak {} dB, {voices} sounds", n("short"), n("integrated"), n("peak"))
        }
        None => "Play the scene to see levels".into(),
    };
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
}
