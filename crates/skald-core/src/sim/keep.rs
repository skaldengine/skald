//! Die Simulation im Spielstand: gepackt und als Text, denn ein Spielstand ist JSON. Steht unter `_sim.<szene>`.
use super::soil;
use crate::{
    save::{bytes, text},
    world::World,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_sim::Sim;

/// Hier liegt ein Stand, der sich nicht laden ließ
const KEPT: &str = "_sim_kept";

impl World {
    /// Beim Speichern und beim Verlassen der Szene
    pub(crate) fn keep_sim(&mut self) {
        let Some(l) = &self.sim else { return };
        // Wer zusieht, behält, was er selbst gespielt hat: Diese hier gehört dem Server
        let t = if l.follows(self) {
            let Some(t) = l.share.own.clone() else { return };
            t
        } else {
            match l.sim.save() {
                Ok(b) => text(&b),
                Err(e) => return log::error!("the simulation cannot be saved: {e:#}"),
            }
        };
        self.store_sim("_sim", t);
    }
    fn store_sim(&mut self, place: &str, t: String) {
        let all = self.store.entry(place).or_insert_with(|| json!({}));
        if let Some(all) = all.as_object_mut() {
            all.insert(self.scene_name.clone(), Value::String(t));
        }
        self.store_dirty = true;
    }
    pub(crate) fn forget_sim(&mut self) {
        let gone = self.store.get_mut("_sim").and_then(Value::as_object_mut).map(|all| {
            all.remove(&self.scene_name);
            all.is_empty()
        });
        if gone == Some(true) {
            self.store.remove("_sim");
        }
    }
    /// Vor dem Skript: weiter, wo der Spielstand aufhört. Lässt er sich nicht lesen, geht es von vorn los, und er
    /// bleibt daneben liegen: Eine Szene, die nicht mehr lädt, wäre schlimmer, und verloren ist so nichts
    pub(crate) fn restore_sim(&mut self) {
        let saved = self.store.get("_sim").and_then(|s| Some(s.get(&self.scene_name)?.as_str()?.to_string()));
        // Läuft jetzt weiter, der alte Stand wäre nur Ballast
        self.forget_sim();
        let Some(t) = saved else { return };
        let Some(mut l) = self.sim.take() else { return };
        match bytes(&t).and_then(|b| Sim::load(l.sim.desc.clone(), &soil(self), &b)) {
            Ok(s) => l.sim = s,
            Err(e) => {
                log::error!("the saved simulation cannot be used and starts anew: {e:#}. The save keeps it as {KEPT}");
                self.sim = Some(l);
                return self.store_sim(KEPT, t);
            }
        }
        for what in &l.sim.lost {
            log::warn!("this save is from another version of the game and loses {what}");
        }
        l.share = Default::default();
        l.share.own = Some(t);
        l.anew(self);
        self.sim = Some(l);
    }
}
