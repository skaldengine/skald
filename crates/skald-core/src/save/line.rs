//! Gelenke, Seile und Wagen einer Szene im Spielstand: was gerissen, durchtrennt oder verstellt ist, und wo die Glieder
//! sind. Sie entstehen bei jedem Aufbau in derselben Reihenfolge, darum genügt ihre Stelle in der Zeile der Szene.
use crate::{phys::Setting, world::World};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::ops::Range;

/// Hier stehen sie zwischen den Dingen einer Szene
pub(super) const JOINTS: &str = "[[joint]]";

/// Eine Zeile `[[rope]]`, `[[joint]]` oder `[[vehicle]]`
pub struct Line {
    key: String,
    /// Ihre Gelenke, das erste hat die Nummer `first`
    first: u32,
    joints: Vec<Option<Setting>>,
    /// Glieder oder Räder
    things: Vec<u32>,
}
#[derive(Serialize, Deserialize)]
struct Kept {
    /// So viele Gelenke hatte sie. Hat sie jetzt mehr oder weniger, ist das Spiel neuer als der Spielstand
    of: usize,
    #[serde(default)]
    gone: Vec<u32>,
    #[serde(default)]
    set: Vec<(u32, Setting)>,
}
impl World {
    /// Eben angelegt: mit den Gelenken `joints` und diesen Dingen
    pub(crate) fn know_line(&mut self, place: &str, name: String, joints: Range<u32>, things: Vec<u32>) {
        let all = self.memory.lines.entry(place.into()).or_default();
        let (mut n, mut key) = (1, name.clone());
        while all.iter().any(|l| l.key == key) {
            n += 1;
            key = format!("{name} {n}");
        }
        let first = joints.start;
        let joints = joints.map(|id| self.phys.joint_setting(id)).collect();
        all.push(Line { key, first, joints, things });
    }
    /// Glieder und Räder mit ihrem Schlüssel
    pub(super) fn line_things(&self, place: &str) -> Vec<(u32, String)> {
        let lines = self.memory.lines.get(place).into_iter().flatten();
        lines.flat_map(|l| l.things.iter().enumerate().map(|(n, id)| (*id, format!("{}/{}", l.key, n + 1)))).collect()
    }
    pub(super) fn note_lines(&self, place: &str) -> Option<Value> {
        let mut all = Map::new();
        for l in self.memory.lines.get(place)? {
            let mut kept = Kept { of: l.joints.len(), gone: vec![], set: vec![] };
            for (k, was) in (0..).zip(&l.joints).filter(|j| j.1.is_some()) {
                match self.phys.joint_setting(l.first + k) {
                    None => kept.gone.push(k),
                    Some(now) if *was != Some(now) => kept.set.push((k, now)),
                    _ => {}
                }
            }
            if !(kept.gone.is_empty() && kept.set.is_empty()) {
                all.insert(l.key.clone(), json!(kept));
            }
        }
        (!all.is_empty()).then_some(Value::Object(all))
    }
    pub(super) fn put_lines(&mut self, place: &str, saved: &Value) {
        for l in self.memory.lines.get(place).into_iter().flatten() {
            let Some(kept) = saved.get(&l.key).and_then(|v| Kept::deserialize(v).ok()) else { continue };
            if kept.of != l.joints.len() {
                continue;
            }
            for (k, s) in kept.set.iter().filter(|s| (s.0 as usize) < kept.of) {
                self.phys.set_joint(l.first + k, s);
            }
            for k in kept.gone.iter().filter(|k| (**k as usize) < kept.of) {
                self.phys.unjoin(l.first + k);
            }
        }
    }
}
