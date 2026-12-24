//! Während gespielt wird: Nur was im Text anders ist, ändert sich in der laufenden Welt, alles andere spielt weiter.
//! Reihen aus `[[place]]` und Streuungen folgen erst nach dem Anhalten.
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
use std::collections::BTreeSet;

impl Editor {
    /// Rückgabe `false`: Es fehlt noch ein Modell, gleich noch einmal
    pub(super) fn change_play(&mut self, live: &mut Live, c: &Changes) -> Result<bool> {
        let s = live.a.scene(&self.docs.scene)?;
        let new: BTreeSet<String> = s.models().filter(|m| !live.a.models.contains_key(*m)).cloned().collect();
        if !new.is_empty() {
            self.fetch(live.a, new);
            return Ok(false);
        }
        let mut w = live.game.world.borrow_mut();
        if !c.added.is_empty() {
            w.know_models(live.a)?;
            self.ask(Ask::Stock);
        }
        let (p, m) = (&self.docs.p, &mut self.docs.map);
        for t in &c.removed {
            remove(&mut w, m, *t);
        }
        for t in &c.changed {
            let own = parts(p, &s, *t);
            match (&own[..], &m.ids(Item::from(*t))[..]) {
                ([d], [id]) if w.can_redo(*id, d) => w.redo(*id, d)?,
                ([], _) => {}
                // Ein Prefab besteht aus vielen Dingen: Es entsteht neu, wie alles, was sich nicht umbauen lässt
                (own, old) if old.len() == 1 || p.info(*t).is_some_and(|i| i.key == "prefab") => {
                    remove(&mut w, m, *t);
                    add(&mut w, m, *t, own)?;
                }
                _ => {}
            }
        }
        for t in &c.added {
            add(&mut w, m, *t, &parts(p, &s, *t))?;
        }
        w.retune_yard(&s);
        if s.compute != w.scene.compute {
            w.set_steps(&s)?;
        }
        if s.screen != w.scene.screen {
            w.set_screens(&s)?;
        }
        (w.scene.env, w.scene.light, w.scene.mist, w.scene.fire) = (s.env, s.light, s.mist, s.fire);
        Ok(true)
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
    for d in all {
        let id = w.spawn(d)?;
        m.of.entry(t.into()).or_default().push(id);
        m.item.insert(id, t.into());
    }
    Ok(())
}
