//! Bewegung einer Figur: `moves/<name>.toml` als Graph aus Zuständen, jeder mit einer Aufnahme, einem Mischraum oder
//! einer Bewegungssuche. Im laufenden Spiel leuchtet der Zustand, in dem die Figur gerade ist.
mod blend;
mod change;
mod motion;
mod read;
mod state;
mod why;

use crate::{
    action::Action,
    editor::Cx,
    graph::{
        self, Mood,
        sheet::{choose, file_name, halves},
    },
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icon, icons, widgets},
};
use egui::{Align, Layout, RichText, ScrollArea, Ui, UiBuilder};
use read::Machine;
use serde_json::{Value, json};
use std::time::Duration;

pub const PANEL: PanelInfo = PanelInfo {
    id: "moves",
    title: "Movement",
    icon: icons::PERSON_SIMPLE_RUN,
    help: "How a character gets around: states, what they play, when they change, and which one is active",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Moves::default()),
};
const ACTIONS: &[Action] = &[
    Action::new("moves.new", "New movement graph …", "", |cx| {
        let hint = "File in moves/. A character uses it with moves = \"name\"";
        cx.ed.prompt = Some(Prompt::new("New movement graph", hint, "", create));
    })
    .icon(icons::PERSON_SIMPLE_RUN)
    .menu("Create"),
    Action::new("moves.state", "New state …", "", |cx| {
        let hint = "It plays one recording to begin with";
        cx.ed.prompt = Some(Prompt::new("New state", hint, "", add));
    })
    .icon(icons::PLUS)
    .when(|cx| !cx.ed.moves.name.is_empty()),
    Action::new("moves.rename", "Rename the state …", "", |cx| {
        let Some(old) = cx.ed.moves.pick.clone() else { return };
        let hint = "Ways to it change as well. Scripts that name it do not";
        cx.ed.prompt = Some(Prompt::new("Rename the state", hint, &old, rename));
    })
    .icon(icons::PENCIL_SIMPLE)
    .when(|cx| cx.ed.moves.pick.as_ref().is_some_and(|p| !p.starts_with('*'))),
];

impl crate::Editor {
    /// `moves/held.toml` hier zeigen. `false`: gehört nicht hierher
    pub fn open_moves(&mut self, file: &str) -> bool {
        let Some(n) = file.strip_prefix("moves/").and_then(|f| f.strip_suffix(".toml")) else { return false };
        self.moves.open(n);
        self.show.push("moves".into());
        true
    }
}
fn path(cx: &Cx) -> String {
    format!("moves/{}.toml", cx.ed.moves.name)
}
fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("moves/{name}.toml");
    let done = cx.ed.edit("New movement graph", |p| {
        p.create(&file)?;
        p.set(p.root(&file).unwrap(), "start", json!("free"))?;
        p.insert(&file, None, "[state.free]\nrest = true\n")
    });
    if done.is_some() {
        cx.ed.open_moves(&file);
        cx.ed.moves.pick = Some("free".into());
    }
}
fn add(cx: &mut Cx, name: &str) {
    let (file, name) = (path(cx), name.trim().to_string());
    let m = read::read(&cx.ed.docs.p, &file);
    let first = cx.live.as_ref().and_then(|l| {
        let n = l.a.libs.names().into_iter().next()?;
        let take = l.a.libs.get(&n).ok()?.takes.keys().next()?.clone();
        Some(format!("{n}/{take}"))
    });
    let first = first.unwrap_or_default();
    if cx.ed.edit(&format!("New state {name}"), |p| change::add(p, &file, &m, &name, &first)).is_some() {
        cx.ed.moves.pick = Some(name);
    }
}
fn rename(cx: &mut Cx, new: &str) {
    let (file, new) = (path(cx), new.trim().to_string());
    let Some(old) = cx.ed.moves.pick.clone().filter(|o| *o != new) else { return };
    let m = read::read(&cx.ed.docs.p, &file);
    if cx.ed.edit(&format!("Rename state {old}"), |p| change::rename(p, &file, &m, &old, &new)).is_some() {
        cx.ed.moves.pick = Some(new);
    }
}

/// Eine laufende Figur, die diese Zustände hat
struct Now {
    who: String,
    state: String,
    take: String,
    /// Tempo zur Seite und nach vorn
    at: [f32; 2],
    /// Neue Auskunft, wenn die letzte alt ist
    why: Option<Value>,
}
fn now(cx: &Cx, m: &Machine, log: &why::Log, t: f64) -> Option<Now> {
    let l = cx.live.as_ref().filter(|_| cx.ed.play.on())?;
    let w = l.game.world.borrow();
    let chosen: Vec<u32> = cx.ed.select.items().iter().flat_map(|i| cx.ed.docs.map.ids(*i)).collect();
    let of = |e: &skald_core::world::Entity| {
        let c = e.char.as_ref()?;
        let r = c.anim.motion.as_ref()?.base.as_ref()?.report();
        m.states.iter().any(|s| s.name == r.state).then_some(())?;
        let back = e.rot.inverse() * c.vel;
        let why = log.stale(&e.name, &r.state, t).then(|| c.anim.explain());
        Some(Now { who: e.name.clone(), state: r.state, take: r.take, at: [back.x, -back.z], why })
    };
    chosen.iter().filter_map(|id| w.get(*id)).find_map(of).or_else(|| w.entities.iter().find_map(of))
}

#[derive(Default)]
struct Moves {
    log: why::Log,
    /// Der Zustand der laufenden Figur bleibt gewählt
    follow: bool,
}
impl Panel for Moves {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut fit = false;
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.add_space(6.0);
            let name = cx.ed.moves.name.clone();
            if let Some(n) = choose(ui, cx, "moves", "toml", &name, "Choose a movement graph") {
                cx.ed.moves.open(&n);
            }
            if widgets::mini(ui, icons::PERSON_SIMPLE_RUN, "New movement graph").clicked() {
                cx.ed.run("moves.new");
            }
            if !name.is_empty() {
                ui.separator();
                if widgets::mini(ui, icons::PLUS, "New state").clicked() {
                    cx.ed.run("moves.state");
                }
                fit = widgets::mini(ui, icons::CORNERS_OUT, "Show everything").clicked();
                let tip = "Keep the state of the running character selected";
                if widgets::tool(ui, true, self.follow, icon(icons::CROSSHAIR), tip, 26.0).clicked() {
                    self.follow ^= true;
                }
            }
        });
        ui.add_space(2.0);
        let file = path(cx);
        if cx.ed.moves.name.is_empty() || cx.ed.docs.p.open(&file).is_err() {
            cx.ed.moves.name.clear();
            let more = "They need recorded motion: skald import brings it in, skald docs motion explains it";
            return widgets::empty(ui, icons::PERSON_SIMPLE_RUN, "No movement graph is open", more);
        }
        let m = read::read(&cx.ed.docs.p, &file);
        let t = ui.input(|i| i.time);
        let mut live = now(cx, &m, &self.log, t);
        match &mut live {
            Some(n) => {
                if let Some(w) = n.why.take() {
                    self.log.take(&n.who, w, t);
                }
                if self.follow {
                    cx.ed.moves.pick = Some(n.state.clone());
                }
            }
            None => self.log = why::Log::default(),
        }
        let r = cx.ed.docs.p.revision();
        let g = cx.ed.moves.graph(r, || read::graph(&m));
        let pick = cx.ed.moves.pick.as_deref().and_then(|k| g.find(k));
        let (left, right) = halves(ui, true);
        if fit {
            cx.ed.moves.view = graph::View::whole();
        }
        let mood = |i: usize| match &live {
            Some(n) if n.state == g.nodes[i].key => Mood::Live,
            _ => Mood::Plain,
        };
        let view = &mut cx.ed.moves.view;
        view.lit = self.log.edge(&g);
        let did = ui.scope_builder(UiBuilder::new().max_rect(left), |ui| graph::show(ui, &g, view, pick, mood)).inner;
        // Wer selbst etwas wählt, will es auch behalten
        self.follow &= did.click.is_none() && !did.away;
        if let Some((i, _)) = did.click {
            cx.ed.moves.pick = Some(g.nodes[i].key.clone());
        } else if did.away {
            cx.ed.moves.pick = None;
        }
        if let Some(n) = &live {
            let t = format!("{}  {}   {}", icons::PLAY, n.who, n.take);
            let at = left.left_bottom() + egui::vec2(10.0, -12.0);
            let font = egui::FontId::proportional(12.0);
            ui.painter().text(at, egui::Align2::LEFT_CENTER, t, font, theme::GOOD);
        }
        let key = pick.map(|i| g.nodes[i].key.clone());
        let one = m.states.iter().find(|s| Some(&s.name) == key.as_ref());
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::strong(
                    one.map_or(if key.is_some() { "From every state" } else { "All states" }, |s| &s.name),
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if one.is_some() && widgets::mini(ui, icons::PENCIL_SIMPLE, "Rename").clicked() {
                        cx.ed.run("moves.rename");
                    }
                });
            });
            ScrollArea::vertical().auto_shrink(false).id_salt(&key).show(ui, |ui| {
                if live.is_some()
                    && let Some(s) = why::show(ui, &self.log)
                {
                    (cx.ed.moves.pick, self.follow) = (Some(s), false);
                }
                match one {
                    Some(s) => {
                        state::one(ui, cx, &file, &m, s, live.as_ref().filter(|n| n.state == s.name).map(|n| n.at))
                    }
                    None => {
                        state::whole(ui, cx, &file, &m, key.as_deref());
                        if m.any.is_empty() && ui.button("Add a way from every state").clicked() {
                            let to = json!([{ "state": m.start, "when": "done" }]);
                            cx.ed.edit("Add a way from every state", |p| p.set(p.root(&file).unwrap(), "to", to));
                            cx.ed.moves.pick = Some(read::ANY.into());
                        }
                        ui.add_space(8.0);
                        let id = ui.scope_id().with("new number");
                        let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
                        let r =
                            ui.add(egui::TextEdit::singleline(&mut t).hint_text("Name of a new number, then Enter"));
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            param(cx, &file, t.trim());
                            t.clear();
                        }
                        ui.data_mut(|d| d.insert_temp(id, t));
                    }
                }
            });
        });
        if cx.ed.play.on() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        if key.is_none() && m.states.is_empty() {
            ui.painter().text(
                left.center(),
                egui::Align2::CENTER_CENTER,
                RichText::new("No state yet").text(),
                egui::FontId::proportional(13.0),
                theme::WEAK,
            );
        }
    }
}
fn param(cx: &mut Cx, file: &str, name: &str) {
    if name.is_empty() || name.contains([' ', '.', '"']) {
        return;
    }
    cx.ed.edit(&format!("New number {name}"), |p| match p.table(file, "param") {
        Some(t) => p.set(t, name, json!(0)),
        None => p.add_table(file, "param", false, json!({ name: 0 })).map(|_| ()),
    });
}
