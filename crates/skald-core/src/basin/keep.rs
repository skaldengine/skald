//! Gewässer im Spielstand: Stand des Spiegels, Dünung und Zuläufe, soweit ein Skript sie geändert hat.
use super::{Pool, Pools, stand::Stand};
use serde::{Deserialize, Serialize};
use skald_render::SeaKept;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    #[serde(flatten)]
    stand: Stand,
    /// Zuläufe mit einer anderen Menge als in der Szene
    #[serde(default)]
    springs: BTreeMap<String, f32>,
    /// Sturm, den ein Skript über das offene Meer gerufen hat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sea: Option<SeaKept>,
}
impl Pool {
    fn new_rates(&self) -> impl Iterator<Item = (String, f32)> {
        let own = |n: &str| self.desc.springs.iter().find(|s| s.name == n).map(|s| s.rate);
        let all = self.basin.iter().flat_map(|b| &b.springs);
        all.filter(move |s| own(&s.name).is_some_and(|r| r != s.rate)).map(|s| (s.name.clone(), s.rate))
    }
    /// `false`: Dieses Gewässer wird hier nicht gerechnet
    pub(super) fn put_rates(&mut self, l: &Level) -> bool {
        for p in self.basin.iter_mut().flat_map(|b| &mut b.springs) {
            p.rate = l.springs.get(&p.name).copied().unwrap_or(p.rate);
        }
        self.basin.is_some()
    }
    pub(super) fn put_level(&mut self, l: &Level) {
        self.put(&l.stand);
        self.put_rates(l);
    }
}
impl Pools {
    pub fn note(&self) -> BTreeMap<String, Level> {
        // Auch von denen, die seit dem Laden noch nicht da waren
        let mut all = self.past.clone();
        for p in self.own().filter(|p| !p.name().is_empty()) {
            let old = all.remove(p.name());
            // Gerechnet wird ein Gewässer der Landschaft nur um die Kamera
            let here: Vec<&Pool> = self.list.iter().filter(|q| q.name() == p.name() && q.basin.is_some()).collect();
            let springs = match here.is_empty() {
                true => old.map(|o| o.springs).unwrap_or_default(),
                false => here.into_iter().flat_map(Pool::new_rates).collect(),
            };
            let stand = p.stand();
            let sea = self.sea.as_ref().filter(|_| p.is_sea()).map(|o| o.sea.keep()).filter(SeaKept::is_called);
            if !stand.is_first() || !springs.is_empty() || sea.is_some() {
                all.insert(p.name().into(), Level { stand, springs, sea });
            }
        }
        all
    }
    /// Was es erst später gibt, etwa mit einer Zone, bekommt seinen Stand dann
    pub fn recall(&mut self, all: BTreeMap<String, Level>) {
        self.past.clear();
        for (name, l) in all {
            let mut known = false;
            if let (Some(k), Some(o)) = (&l.sea, &mut self.sea) {
                o.sea.go_back(k);
            }
            for p in self.own_mut().filter(|p| p.name() == name) {
                p.put(&l.stand);
                known = true;
            }
            let mut fed = l.springs.is_empty();
            for p in self.list.iter_mut().filter(|p| p.name() == name) {
                fed |= p.put_rates(&l);
            }
            if !known || !fed {
                self.past.insert(name, l);
            }
        }
        self.tell();
    }
}
