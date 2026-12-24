//! Festkörper im Spielstand, den ein Skript dem Ding erst gab oder dessen Eigenheiten es geändert hat.
use crate::{
    scene::ColliderDesc,
    world::{Body, World},
};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Form, Eigenheiten und Masse in kg, 0 = fest
#[derive(Serialize, Deserialize)]
pub(super) struct Made {
    pub desc: ColliderDesc,
    pub mass: f32,
}
/// Dasselbe, nur mit anderen Eigenheiten: Dann bleibt der Körper und mit ihm, was an ihm hängt
fn kin(a: &ColliderDesc, b: &ColliderDesc) -> bool {
    let ColliderDesc { gravity, drag, spin_drag, lock, center, belt, .. } = b.clone();
    *b == ColliderDesc { gravity, drag, spin_drag, lock, center, belt, ..a.clone() }
}
impl World {
    /// Ein Boot an der Leine bleibt daran
    pub(super) fn note_moor(&self, id: u32, m: &mut Map<String, Value>) {
        m.extend(self.phys.moored(id).map(|l| ("moor".into(), json!(l))));
    }
    pub(super) fn put_moor(&mut self, id: u32, m: &Map<String, Value>) {
        let line = m.get("moor").and_then(|l| <(Vec3, f32)>::deserialize(l).ok());
        if let (Some(l), Some(h)) = (line, self.phys.helm(id)) {
            h.moor = Some(l);
        }
    }
    /// Dem Ding den Festkörper aus dem Spielstand geben. Ist es ein anderer, bleibt er vorerst ausgeschaltet
    pub(super) fn regain_body(&mut self, id: u32, v: &Value) {
        let Ok(Made { desc, mass }) = Made::deserialize(v) else { return };
        let Some(e) = self.get(id).filter(|e| e.body2.is_none() && mass >= 0.0) else { return };
        if e.body.as_ref().is_some_and(|b| b.mass == mass && kin(&b.desc, &desc)) {
            if let Err(e) = self.change_nature(id, |d| *d = desc) {
                log::warn!("save: {e:#}");
            }
            return;
        }
        self.phys.remove(id);
        if let Some(e) = self.get_mut(id) {
            let (at, rode) = Default::default();
            e.body = Some(Body { desc: desc.into(), mass, on: false, at, rode });
        }
    }
}
