//! Geschichte: Gespräche und Aufgaben als Graph, Tatsachen als Tabelle, und im laufenden Spiel, wo man gerade steht.
//! Alles sind Texte in `dialogue/`, `quests/` und `facts.toml`, hier ändert man dieselben.
mod facts;
mod ink;
mod live;
mod quest;
mod quests;
mod talk;
mod talks;

use crate::{
    action::Action,
    editor::Cx,
    graph::{Graph, View},
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};
use serde_json::{Value, json};
use std::sync::Arc;

pub const PANEL: PanelInfo = PanelInfo {
    id: "story",
    title: "Story",
    icon: icons::CHATS,
    help: "Conversations and quests as graphs, facts as a table, and where the running game is in them",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("story.talk", "New conversation …", "", |cx| {
        let hint = "File in dialogue/. Scripts start it with dialogue.play(\"name\")";
        cx.ed.prompt = Some(Prompt::new("New conversation", hint, "", talks::create));
    })
    .icon(icons::CHATS)
    .menu("Create"),
    Action::new("story.quest", "New quest …", "", |cx| {
        let hint = "File in quests/. It gets one step to begin with";
        cx.ed.prompt = Some(Prompt::new("New quest", hint, "", quests::create));
    })
    .icon(icons::FLAG)
    .menu("Create"),
    Action::new("story.fact", "New fact …", "", |cx| cx.ed.prompt = Some(facts::ask()))
        .icon(icons::CHECK_SQUARE)
        .menu("Create"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Talks,
    Quests,
    Facts,
}
impl Page {
    const ALL: [(Page, &'static str, &'static str); 3] = [
        (Page::Talks, "Conversations", icons::CHATS),
        (Page::Quests, "Quests", icons::FLAG),
        (Page::Facts, "Facts", icons::CHECK_SQUARE),
    ];
}
/// Ein offener Text mit seinem Graphen
#[derive(Default)]
pub struct Sheet {
    /// Name ohne Ordner und Endung, leer: keiner
    pub name: String,
    /// Gewählter Kasten
    pub pick: Option<String>,
    pub view: View,
    graph: Option<(u64, Arc<Graph>)>,
}
impl Sheet {
    fn open(&mut self, name: &str) {
        if self.name != name {
            *self = Self { name: name.into(), ..Default::default() };
        }
    }
    /// Neu gerechnet, sobald sich ein Text geändert hat
    fn graph(&mut self, revision: u64, make: impl FnOnce() -> Graph) -> Arc<Graph> {
        if self.graph.as_ref().is_none_or(|g| g.0 != revision) {
            self.graph = Some((revision, Arc::new(make())));
        }
        self.graph.as_ref().unwrap().1.clone()
    }
}
#[derive(Default)]
pub struct Story {
    pub page: Page,
    pub talk: Sheet,
    pub quest: Sheet,
    /// Suche in den Tatsachen
    pub find: String,
    pub now: live::Now,
}
impl crate::Editor {
    /// `dialogue/halm.talk`, `quests/brot.toml` oder `facts.toml` hier zeigen. `false`: gehört nicht hierher
    pub fn open_story(&mut self, file: &str) -> bool {
        let of = |a: &str, b: &str| file.strip_prefix(a).and_then(|f| f.strip_suffix(b)).map(String::from);
        let s = &mut self.story;
        if let Some(n) = of("dialogue/", ".talk") {
            s.page = Page::Talks;
            s.talk.open(&n);
        } else if let Some(n) = of("quests/", ".toml") {
            s.page = Page::Quests;
            s.quest.open(&n);
        } else if file == facts::FILE {
            s.page = Page::Facts;
        } else {
            return false;
        }
        self.show.push("story".into());
        true
    }
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!(null)
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        live::watch(cx);
        match cx.ed.story.page {
            Page::Talks => talks::ui(ui, cx),
            Page::Quests => quests::ui(ui, cx),
            Page::Facts => {
                bar(ui, cx, |_, _| {});
                facts::ui(ui, cx);
            }
        }
        if cx.ed.play.on() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}
/// Leiste oben: was für Texte, dann was die Seite dazu braucht
fn bar(ui: &mut Ui, cx: &mut Cx, more: impl FnOnce(&mut Ui, &mut Cx)) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        for (p, title, icon) in Page::ALL {
            let on = cx.ed.story.page == p;
            let t = RichText::new(format!("{icon}  {title}")).size(12.5);
            if ui.selectable_label(on, t.color(if on { theme::BRIGHT } else { theme::WEAK })).clicked() {
                cx.ed.story.page = p;
            }
        }
        ui.separator();
        more(ui, cx);
    });
    ui.add_space(2.0);
}
/// Auswahl einer Datei. Rückgabe: die neu gewählte
fn choose(ui: &mut Ui, cx: &Cx, dir: &str, ext: &str, now: &str, none: &str) -> Option<String> {
    let all = cx.live.as_ref().map_or_else(|| on_disk(cx, dir, ext), |l| l.a.list(dir, ext));
    let mut out = None;
    let shown = if now.is_empty() { none } else { now };
    egui::ComboBox::from_id_salt(dir).width(150.0).selected_text(shown).icon(widgets::caret).show_ui(ui, |ui| {
        for n in &all {
            if ui.selectable_label(*n == now, n).clicked() {
                out = Some(n.clone());
            }
        }
        if all.is_empty() {
            ui.weak("This game has none yet");
        }
    });
    // Gibt es nur einen, muss niemand wählen
    out.or_else(|| all.first().filter(|_| now.is_empty()).cloned())
}
/// Solange das Spiel noch lädt
fn on_disk(cx: &Cx, dir: &str, ext: &str) -> Vec<String> {
    let all = skald_core::files::walk(cx.ed.docs.p.game().join(dir)).into_iter();
    let mut v: Vec<String> = all
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .collect();
    v.sort();
    v
}
/// Graph links, Bearbeiten rechts
fn halves(ui: &mut Ui, wide: bool) -> (egui::Rect, egui::Rect) {
    let all = ui.available_rect_before_wrap();
    let side = if wide { (all.width() * 0.36).clamp(250.0, 520.0) } else { 0.0 };
    let (a, b) = all.split_left_right_at_x(all.right() - side);
    if side > 0.0 {
        ui.painter().vline(b.left(), b.y_range(), egui::Stroke::new(1.0, theme::LINE));
    }
    (a, b.shrink2(egui::vec2(8.0, 6.0)))
}
/// Dateiname aus einer Eingabe
fn file_name(name: &str) -> Option<String> {
    let n = name.trim().to_lowercase().replace([' ', '/', '\\', '.'], "_");
    (!n.is_empty()).then_some(n)
}
