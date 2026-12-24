//! Gewässer im Spielstand: Stand des Spiegels, Dünung und Zuläufe, soweit ein Skript sie geändert hat.
use super::{Pool, Pools};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stand {
    lift: f32,
    goal: f32,
    pace: f32,
    rouse: (f32, f32),
    gain: f32,
    /// Zuläufe mit einer anderen Menge als in der Szene
    #[serde(default)]
    springs: BTreeMap<String, f32>,
}
impl Pool {
    fn stand(&self) -> Option<Stand> {
        let own = |n: &str| self.desc.springs.iter().find(|s| s.name == n).map(|s| s.rate);
        let all = self.basin.iter().flat_map(|b| &b.springs).filter(|s| own(&s.name).is_some_and(|r| r != s.rate));
        let springs: BTreeMap<_, _> = all.map(|s| (s.name.clone(), s.rate)).collect();
        let gain = self.swell.as_ref().map_or(1.0, |s| s.gain);
        let still = self.lift == 0.0 && self.goal == 0.0 && self.rouse.0 == 1.0 && gain == 1.0;
        let (lift, goal, pace, rouse) = (self.lift, self.goal, self.pace, self.rouse);
        (!still || !springs.is_empty()).then_some(Stand { lift, goal, pace, rouse, gain, springs })
    }
    pub(super) fn put_stand(&mut self, s: &Stand) {
        (self.lift, self.goal, self.pace, self.rouse) = (s.lift, s.goal, s.pace, s.rouse);
        if let Some(w) = &mut self.swell {
            w.gain = s.gain;
        }
        for p in self.basin.iter_mut().flat_map(|b| &mut b.springs) {
            p.rate = s.springs.get(&p.name).copied().unwrap_or(p.rate);
        }
    }
}
impl Pools {
    pub fn note(&self) -> BTreeMap<String, Stand> {
        // Auch von denen, die seit dem Laden noch nicht da waren
        let mut all = self.past.clone();
        let named = self.list.iter().filter(|p| !p.name().is_empty());
        all.extend(named.filter_map(|p| Some((p.name().to_string(), p.stand()?))));
        all
    }
    /// Was es erst später gibt, etwa mit einer Zone, bekommt seinen Stand dann
    pub fn recall(&mut self, mut all: BTreeMap<String, Stand>) {
        for p in &mut self.list {
            if let Some(s) = all.remove(p.name()) {
                p.put_stand(&s);
            }
        }
        self.past = all;
    }
}
