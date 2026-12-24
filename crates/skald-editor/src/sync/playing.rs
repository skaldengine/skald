//! Während gespielt wird: Nur was im Text anders ist, ändert sich in der laufenden Welt, alles andere spielt weiter.
//! Reihen aus `[[place]]`, Streuungen, Seile, Stoffe, Gelenke, Zonen, Land, Wetter und Klang folgen erst nach dem
//! Anhalten.
use super::models;
use crate::{
    docs::WorldMap,
    editor::{Ask, Editor, Live},
};
use anyhow::Result;
use skald_core::{
    scene::{EntityDesc, SceneDesc},
    world::World,
};
use skald_edit::{Changes, Item, Project, ThingId};
use std::{collections::BTreeSet, mem::take, rc::Rc};

impl Editor {
    /// Vor dem Spielen, `w` ist noch die bearbeitete Welt: Ihr Text zeigt beim ersten Eingriff, was daran neu ist
    pub fn before_play(&mut self, w: &World) {
        self.sync.text = Some(Box::new(w.scene.clone()));
    }
    /// Beim Spielen zeigen dieselben Nummern auf andere Dinge. `w` entstand aus dem Text, wie er jetzt ist
    pub fn enter_play(&mut self, w: &World) {
        if self.docs.inside.is_some() {
            self.docs.set_inside(None);
            self.select.clear();
        }
        self.remap(w);
        (self.sync.seen, self.sync.last) = (self.docs.p.revision(), None);
        self.forget_changes();
        self.warn_unsaved_scripts();
        let files = take(&mut self.sync.late).files;
        self.sync.late = Changes { files, ..Default::default() };
    }
    /// Zurückgespult, ein anderes Skript, eine andere Szene: Dann läuft eine neue Welt, in der jedes Ding eine andere
    /// Nummer haben kann
    pub(super) fn follow_play(&mut self, live: &Live) {
        let now = &live.game.world;
        if self.play.on() && !self.sync.shown.ptr_eq(&Rc::downgrade(now)) {
            self.sync.shown = Rc::downgrade(now);
            self.remap(&now.borrow());
        }
    }
    /// Nach dem Spielen steht wieder die alte Welt da. Sie holt nach, was sich im Text inzwischen getan hat
    pub fn back_to_edit(&mut self, w: &World) {
        self.remap(w);
        (self.sync.seen, self.sync.last) = (u64::MAX, None);
        self.sync.late.files.append(&mut self.sync.drawn);
        // Effekte und Klänge kennt sie nur, wie sie vor dem Spielen waren
        self.sync.late.files.extend(["effects/", "sound.toml"].map(String::from));
        self.sync.text = None;
        self.sync.hidden.clear();
    }
    /// Rückgabe `false`: Es fehlt noch ein Modell, gleich noch einmal. Ein Fehler nimmt nur mit, was ihn ausgelöst hat
    pub(super) fn change_play(&mut self, live: &mut Live, c: &Changes) -> Result<bool> {
        let mut s = match live.a.scene(&self.docs.scene) {
            Ok(s) => s,
            Err(e) => {
                // Bis der Text wieder stimmt, bleibt vorgemerkt, was sich geändert hat
                self.sync.late = c.clone();
                return Err(e);
            }
        };
        let new: BTreeSet<String> = s.models().filter(|m| !live.a.models.contains_key(*m)).cloned().collect();
        if !new.is_empty() {
            self.fetch(live.a, new);
            return Ok(false);
        }
        let mut w = live.game.world.borrow_mut();
        if w.scene_name != self.docs.scene {
            // Das Spiel ist gerade in einer anderen. Kehrt es zurück, entsteht diese aus dem neuen Text
            self.sync.text = Some(Box::new(s));
            return Ok(true);
        }
        w.lift(&mut s);
        let before = self.sync.text.take().unwrap_or_else(|| Box::new(w.scene.clone()));
        let mut bad = vec![];
        if !c.added.is_empty() || models(&before) != models(&s) {
            bad.extend(w.know_models(live.a).err());
            self.ask(Ask::Stock);
        }
        let (p, m) = (&self.docs.p, &mut self.docs.map);
        for t in &c.removed {
            remove(&mut w, m, *t);
        }
        for t in &c.changed {
            let own = parts(p, &s, *t);
            match (&own[..], &m.ids(Item::from(*t))[..]) {
                ([d], [id]) if w.can_redo(*id, d) => bad.extend(w.redo(*id, d).err()),
                ([], _) => {}
                // Ein Prefab besteht aus vielen Dingen: Es entsteht neu, wie alles, was sich nicht umbauen lässt oder mit
                // dem Text davor nicht entstehen konnte
                (own, old) if old.len() <= 1 || p.info(*t).is_some_and(|i| i.key == "prefab") => {
                    remove(&mut w, m, *t);
                    bad.extend(add(&mut w, m, *t, own).err());
                }
                _ => {}
            }
        }
        for t in &c.added {
            bad.extend(add(&mut w, m, *t, &parts(p, &s, *t)).err());
        }
        bad.extend(w.retune(&before, &s).err());
        self.sync.text = Some(Box::new(s));
        bad.into_iter().next().map_or(Ok(true), Err)
    }
}
/// Was dieses Stück Text in die Welt stellt: ein Ding oder die Teile eines Prefabs
fn parts<'s>(p: &Project, s: &'s SceneDesc, t: ThingId) -> Vec<&'s EntityDesc> {
    let own = |d: &&EntityDesc| d.origin.as_ref().is_some_and(|o| p.resolve(o.root(), None) == Some(t.into()));
    s.entity.iter().filter(own).collect()
}
fn remove(w: &mut World, m: &mut WorldMap, t: ThingId) {
    for id in m.ids(Item::from(t)) {
        w.remove(id);
        m.item.remove(&id);
        m.part.remove(&id);
    }
    m.of.retain(|i, _| i.thing != t);
    m.rows.remove(&t);
}
fn add(w: &mut World, m: &mut WorldMap, t: ThingId, all: &[&EntityDesc]) -> Result<()> {
    let mut bad = None;
    for d in all {
        match w.spawn(d) {
            Ok(id) => {
                m.of.entry(t.into()).or_default().push(id);
                m.item.insert(id, t.into());
            }
            Err(e) => drop(bad.get_or_insert(e)),
        }
    }
    bad.map_or(Ok(()), Err)
}
