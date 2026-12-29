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
use std::{
    collections::{BTreeSet, HashMap},
    mem::take,
    rc::Rc,
};

impl Editor {
    pub fn before_play(&mut self, w: &World) {
        self.log.forget_scripts();
        self.sync.text = Some(Box::new(w.scene.clone()));
    }
    pub fn enter_play(&mut self, w: &World) {
        if self.docs.inside.is_some() {
            self.docs.set_inside(None);
            self.select.clear();
        }
        self.sync.kept.clear();
        self.remap(w);
        (self.sync.seen, self.sync.last) = (self.docs.p.revision(), None);
        self.forget_changes();
        self.warn_unsaved_scripts();
        let files = take(&mut self.sync.late).files;
        self.sync.late = Changes { files, ..Default::default() };
    }
    pub(super) fn follow_play(&mut self, live: &Live) {
        let now = &live.game.world;
        if self.play.on() && !self.sync.shown.ptr_eq(&Rc::downgrade(now)) {
            self.sync.shown = Rc::downgrade(now);
            self.sync.kept.clear();
            self.remap(&now.borrow());
        }
    }
    pub fn adopt(&mut self, all: Vec<(ThingId, Vec<u32>)>) {
        self.sync.kept.extend(all);
    }
    pub(crate) fn map_kept(&mut self, w: &World) {
        for (t, ids) in self.sync.kept.iter().filter(|(t, _)| self.docs.p.info(**t).is_some()) {
            hold(&mut self.docs.map, *t, ids.iter().copied().filter(|id| w.get(*id).is_some()));
        }
    }
    pub fn back_to_edit(&mut self, w: &World) {
        self.sync.kept.clear();
        self.remap(w);
        (self.sync.seen, self.sync.last) = (u64::MAX, None);
        self.sync.late.files.append(&mut self.sync.drawn);
        self.sync.late.files.extend(["effects/", "sound.toml"].map(String::from));
        self.sync.text = None;
        self.sync.hidden.clear();
    }
    pub(super) fn change_play(&mut self, live: &mut Live, c: &Changes) -> Result<bool> {
        let mut s = match live.a.scene(&self.docs.scene) {
            Ok(s) => s,
            Err(e) => {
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
            s.under.0 = None;
            self.sync.text = Some(Box::new(s));
            return Ok(true);
        }
        s.under.0 = None;
        w.lift(&mut s);
        let before = self.sync.text.take().unwrap_or_else(|| Box::new(w.scene.clone()));
        let mut bad = vec![];
        if !c.added.is_empty() || models(&before) != models(&s) {
            bad.extend(w.know_models(live.a).err());
            self.ask(Ask::Stock);
        }
        let (p, m, kept) = (&self.docs.p, &mut self.docs.map, &mut self.sync.kept);
        for t in &c.removed {
            match kept.contains_key(t) {
                true => forget(m, *t),
                false => remove(&mut w, m, *t),
            }
        }
        for t in &c.changed {
            let own = parts(p, &s, *t);
            match (&own[..], &m.ids(Item::from(*t))[..]) {
                ([d], [id]) if w.can_redo(*id, d) => bad.extend(w.redo(*id, d).err()),
                ([], _) => {}
                (own, old) if old.len() <= 1 || p.info(*t).is_some_and(|i| i.key == "prefab") => {
                    kept.remove(t);
                    remove(&mut w, m, *t);
                    bad.extend(add(&mut w, m, *t, own).err());
                }
                _ => {}
            }
        }
        for t in &c.added {
            if let Some(ids) = kept.get(t) {
                hold(m, *t, ids.iter().copied().filter(|id| w.get(*id).is_some()));
                continue;
            }
            bad.extend(add(&mut w, m, *t, &parts(p, &s, *t)).err());
        }
        bad.extend(w.retune(&before, &s).err());
        self.sync.text = Some(Box::new(s));
        bad.into_iter().next().map_or(Ok(true), Err)
    }
}
fn parts<'s>(p: &Project, s: &'s SceneDesc, t: ThingId) -> Vec<&'s EntityDesc> {
    let own = |d: &&EntityDesc| d.origin.as_ref().is_some_and(|o| p.resolve(o.root(), None) == Some(t.into()));
    s.entity.iter().filter(own).collect()
}
fn hold(m: &mut WorldMap, t: ThingId, ids: impl Iterator<Item = u32>) {
    for id in ids {
        m.of.entry(t.into()).or_default().push(id);
        m.item.insert(id, t.into());
    }
}
fn remove(w: &mut World, m: &mut WorldMap, t: ThingId) {
    m.ids(Item::from(t)).into_iter().for_each(|id| w.remove(id));
    forget(m, t);
}
fn forget(m: &mut WorldMap, t: ThingId) {
    for id in m.ids(Item::from(t)) {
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
