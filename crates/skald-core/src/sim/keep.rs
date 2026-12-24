//! Die Simulation im Spielstand: gepackt und als Text, denn ein Spielstand ist JSON. Steht unter `_sim.<szene>`.
use super::soil;
use crate::{
    save::{bytes, text},
    world::World,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_sim::Sim;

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
        let all = self.store.entry("_sim").or_insert_with(|| json!({}));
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
    /// Vor dem Skript: weiter, wo der Spielstand aufhört
    pub(crate) fn restore_sim(&mut self) -> Result<()> {
        let saved = self.store.get("_sim").and_then(|s| Some(s.get(&self.scene_name)?.as_str()?.to_string()));
        // Läuft jetzt weiter, der alte Stand wäre nur Ballast
        self.forget_sim();
        let Some(t) = saved else { return Ok(()) };
        let b = bytes(&t)?;
        let Some(mut l) = self.sim.take() else { return Ok(()) };
        l.sim = Sim::load(l.sim.desc.clone(), &soil(self), &b)?;
        l.share = Default::default();
        l.share.own = Some(t);
        l.anew(self);
        self.sim = Some(l);
        Ok(())
    }
}
