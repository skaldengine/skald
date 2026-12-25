//! Das Fenster dazu: neuer Name, wo es überall beim Namen genannt wird, und was sich davon mit ändert.
mod sheet;

pub(crate) use sheet::{note, place};

use super::{Done, Way, follow, show, stay};
use crate::{asset::AssetKind, editor::Cx, question::shade_at, theme, toast::Tone};
use anyhow::Result;
use egui::{Align2, Context, Frame, Id, Key, Margin, Order, Stroke, vec2};
use skald_edit::{Named, Use, Uses};
use std::{collections::BTreeSet, thread::JoinHandle};

pub struct Window {
    what: Named,
    name: String,
    way: Way,
    /// Der neue Name
    text: String,
    /// Material: seine Datei, wo es danach stehen soll, und alle, die es gibt
    home: String,
    file: String,
    files: Vec<String>,
    /// Alle anderen dieser Art, und welches davon beim Löschen an seine Stelle tritt. Leer: keines
    others: Vec<String>,
    instead: String,
    uses: Uses,
    picked: Vec<bool>,
    /// Stand der Texte, zu dem `uses` gehört
    seen: Option<u64>,
    /// Modelle, die dieses Material selbst mitbringen. `true`: liegt im Spiel
    models: Vec<(String, bool)>,
    job: Option<JoinHandle<Vec<(String, bool)>>>,
    error: String,
    fresh: bool,
}
impl Window {
    pub(super) fn new(cx: &mut Cx, what: Named, name: &str, way: Way, mut others: Vec<String>) -> Self {
        others.retain(|n| n != name);
        let (mut home, mut files, mut job) = (String::new(), vec![], None);
        if what == Named::Material {
            home = cx.ed.docs.p.material(name).map(|m| m.0).unwrap_or_default();
            files = cx.ed.docs.p.material_files();
            job = Some(name).filter(|_| way != Way::Copy).and_then(|n| models(cx, n));
        }
        let text = if way == Way::Copy { format!("{name}_copy") } else { name.into() };
        Self {
            what,
            name: name.into(),
            way,
            text,
            file: home.clone(),
            home,
            files,
            others,
            instead: String::new(),
            uses: Uses::default(),
            picked: vec![],
            seen: None,
            models: vec![],
            job,
            error: String::new(),
            fresh: true,
        }
    }
    /// Die Stellen neu suchen, sobald sich ein Text geändert hat
    fn look(&mut self, cx: &Cx) {
        if let Some(j) = self.job.take_if(|j| j.is_finished()) {
            self.models = j.join().unwrap_or_default();
        }
        let now = cx.ed.docs.p.revision();
        if self.way == Way::Copy || self.seen == Some(now) {
            return;
        }
        self.seen = Some(now);
        self.uses = cx.ed.docs.p.uses(self.what, &self.name);
        self.picked = self.uses.all.iter().map(|u| u.sure).collect();
    }
    /// Warum es so nicht geht, noch bevor jemand es versucht
    fn wrong(&self) -> Option<String> {
        let own = self.models.iter().filter(|m| m.1).map(|m| m.0.as_str());
        let own: Vec<&str> = own.take(6).collect();
        if !own.is_empty() && (self.way == Way::Delete || self.text.trim() != self.name) {
            return Some(format!(
                "Models of this game carry the name {} inside their files: {}. Make a copy under the new name instead \
                 and paint it on",
                self.name,
                own.join(", ")
            ));
        }
        (self.way == Way::Delete && self.what == Named::Scene && self.others.is_empty())
            .then(|| "This is the only scene of the game, make another first".into())
    }
    /// Alles auf einmal, ein Schritt im Verlauf
    fn run(&self, cx: &mut Cx) -> Result<()> {
        let (what, name, to) = (self.what, self.name.as_str(), self.text.trim());
        let picked: Vec<Use> = self.uses.all.iter().zip(&self.picked).filter(|u| *u.1).map(|u| u.0.clone()).collect();
        let p = &mut cx.ed.docs.p;
        let before = p.step_id();
        let to = match self.way {
            Way::Rename => {
                let file = self.file.trim().replace('\\', "/");
                p.transact(&format!("Rename {name} to {to}"), |p| {
                    let moves = file != self.home;
                    if to != name || !moves {
                        p.rename_asset(what, name, to, &picked)?;
                    }
                    if moves { p.move_material(to, &file) } else { Ok(()) }
                })?;
                to
            }
            Way::Copy => {
                p.copy_asset(what, name, to)?;
                to
            }
            Way::Delete => {
                let to = Some(self.instead.as_str()).filter(|n| !n.is_empty());
                p.delete_asset(what, name, to, &picked)?;
                to.unwrap_or_default()
            }
        };
        let step = p.step_id();
        if step != before {
            let (from, to) = (name.to_string(), to.to_string());
            cx.ed.naming.done.push(Done { step, what, way: self.way, from, to });
        }
        if self.way == Way::Rename {
            follow(cx, what, name, to);
        }
        stay(cx, &[to]);
        cx.ed.save();
        cx.ed.library.again();
        let t = match self.way {
            Way::Rename if to == name => format!("{name} is in {} now", self.file),
            Way::Rename => format!("{name} is called {to} now"),
            Way::Copy => format!("{to} is a copy of {name}"),
            Way::Delete => format!("{name} is deleted, undo brings it back"),
        };
        cx.ed.toasts.add(Tone::Good, t);
        match (self.way, what) {
            (Way::Copy, Named::Scene) => show(cx, to),
            (Way::Copy, Named::Material) => cx.ed.open_material(to),
            _ => {}
        }
        Ok(())
    }
}
/// Welche Modelle bringen dieses Material mit? Gelesen wird nebenher, nur der Anfang jeder Datei
fn models(cx: &Cx, name: &str) -> Option<JoinHandle<Vec<(String, bool)>>> {
    let all: Vec<_> = cx.ed.library.all.get(&AssetKind::Model)?.values().cloned().collect();
    let name = name.to_string();
    let work = move || {
        let has = |h: (Vec<String>, bool)| h.0.contains(&name);
        let own = all.into_iter().filter(|e| skald_asset::RawMesh::head(&e.file).is_ok_and(has));
        own.map(|e| (e.asset.name, e.own)).collect::<BTreeSet<_>>().into_iter().collect()
    };
    std::thread::Builder::new().name("names in models".into()).spawn(work).ok()
}
/// Einmal je Bild im Hauptfenster
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut w) = cx.ed.naming.window.take() else { return };
    // Eine Frage oder ein Spielstart geht vor
    if cx.ed.play.on() {
        return;
    }
    w.look(cx);
    if w.job.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    let mut hit = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(false);
    // Auswahlfelder klappen in `Foreground` auf, also liegt das Fenster nicht darüber
    shade_at(ctx, "naming shade", Order::Middle);
    let area = egui::Area::new(Id::unique("naming")).order(Order::Foreground);
    area.anchor(Align2::CENTER_TOP, vec2(0.0, 90.0)).show(ctx, |ui| {
        crate::named::Named::named(&*ui, egui::Role::Dialog, "Names");
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.0).min(600.0));
            hit = hit.or(w.sheet(ui));
        });
    });
    match hit {
        Some(false) => return,
        Some(true) => {
            // Nichts hat sich geändert: Das Fenster bleibt offen und sagt, warum
            match w.run(cx) {
                Ok(()) => return,
                Err(e) => w.error = format!("{e:#}"),
            }
        }
        None => {}
    }
    cx.ed.naming.window = Some(w);
}
