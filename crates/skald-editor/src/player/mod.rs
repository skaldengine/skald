//! Was der Spieler einstellen kann: Handlungen mit ihren Tasten (`input.toml`) und Optionen (`settings.toml`).
mod keys;
mod listen;
mod options;

use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons},
};
use egui::{RichText, Ui};
pub use listen::Listen;
pub use options::{FILE as OPTIONS, choose, chosen};
use serde_json::{Value, json};
use skald_core::{settings::Settings, words::Words};

pub const PANEL: PanelInfo = PanelInfo {
    id: "player",
    title: "Keys and options",
    icon: icons::GAME_CONTROLLER,
    help: "Actions with their keys and buttons, and what the player can choose in the menu",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("player.action", "New action …", "", |cx| {
        let hint = "Name for scripts: input:pressed(\"name\"). Letters, digits and _";
        cx.ed.prompt = Some(Prompt::new("New action", hint, "", keys::create));
    })
    .icon(icons::KEYBOARD)
    .menu("Create"),
    Action::new("player.option", "New option …", "", |cx| {
        let hint = "Page and name, like game.difficulty. Scripts read it with settings:get(\"game.difficulty\")";
        cx.ed.prompt = Some(Prompt::new("New option", hint, "game.", options::create));
    })
    .icon(icons::SLIDERS_HORIZONTAL)
    .menu("Create"),
];

#[derive(Default)]
pub struct Player {
    /// Optionen statt Tasten
    pub options: bool,
    /// Diese Taste wird gerade neu belegt
    pub listen: Option<Listen>,
    /// Handlung oder Option, deren Angaben rechts stehen
    pub pick: String,
    find: String,
    /// Die Zeile von `pick` in Sicht rollen
    reveal: bool,
    /// Zuletzt lesbarer Stand und was am jetzigen nicht stimmt
    read: Option<(u64, Settings, String)>,
}
/// Wort in der Sprache des Editors
fn word(w: &Words, else_: &str) -> String {
    let t = w.get("en");
    if t.is_empty() { else_.into() } else { t.into() }
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let k = &mut cx.ed.player;
            for (on, t) in [(false, "Keys"), (true, "Options")] {
                if ui.selectable_label(k.options == on, t).clicked() {
                    (k.options, k.pick, k.listen) = (on, String::new(), None);
                }
            }
            ui.separator();
            let new = if k.options { ("player.option", "New option") } else { ("player.action", "New action") };
            if theme::widgets::mini(ui, icons::PLUS, new.1).clicked() {
                cx.ed.run(new.0);
            }
            ui.set_max_width(240.0 + ui.min_rect().width());
            theme::widgets::search(ui, &mut cx.ed.player.find, "Search");
            if cx.ed.play.on() {
                let t = "The running game keeps its keys until the next start";
                ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
            }
        });
        ui.add_space(3.0);
        let (s, bad) = read(cx);
        if !bad.is_empty() {
            ui.label(RichText::new(format!("  {}  {bad}", icons::WARNING)).size(12.0).color(theme::BAD));
        }
        if cx.ed.player.options { options::ui(ui, cx, &s) } else { keys::ui(ui, cx, &s) }
    }
}
/// Beide Dateien, mit dem, was jedes Spiel von sich aus hat
fn read(cx: &mut Cx) -> (Settings, String) {
    let r = cx.ed.docs.stamp();
    if let Some((_, s, bad)) = cx.ed.player.read.as_ref().filter(|s| s.0 == r) {
        return (s.clone(), bad.clone());
    }
    let packs = cx.live.as_ref().map(|l| l.a.packs.clone()).unwrap_or_default();
    let p = &mut cx.ed.docs.p;
    let mut text = |f: &str| p.open(f).ok().and_then(|_| p.text(f)).unwrap_or_default();
    let (keys, options) = (text(keys::FILE), text(options::FILE));
    let old = cx.ed.player.read.take().map(|r| r.1);
    let (s, bad) = match Settings::with_packages(&packs, &keys, &options) {
        Ok(s) => (s, String::new()),
        // Ein halb fertiger Eintrag soll sich hier auch wieder richten lassen
        Err(e) => (old.unwrap_or_else(Settings::builtin), format!("{e:#}")),
    };
    // Das Öffnen selbst kann den Stand erhöhen
    cx.ed.player.read = Some((cx.ed.docs.stamp(), s.clone(), bad.clone()));
    (s, bad)
}
/// Beschriftung in allen Sprachen des Spiels, sonst nur eine
fn label(name: &str) -> Value {
    let mut c = name.replace('_', " ").chars().collect::<Vec<_>>();
    if let Some(f) = c.first_mut() {
        *f = f.to_ascii_uppercase();
    }
    json!(c.into_iter().collect::<String>())
}
/// Zwei Spalten: links die Liste, rechts die Angaben zum Gewählten
fn halves(ui: &Ui, wide: bool) -> (egui::Rect, egui::Rect) {
    let all = ui.available_rect_before_wrap();
    let right = if wide { (all.width() * 0.36).clamp(240.0, 420.0) } else { 0.0 };
    let (a, b) = all.split_left_right_at_x(all.right() - right);
    if wide {
        ui.painter().vline(b.left(), all.y_range(), egui::Stroke::new(1.0, theme::LINE));
    }
    (a, b.shrink2(egui::vec2(6.0, 4.0)))
}
