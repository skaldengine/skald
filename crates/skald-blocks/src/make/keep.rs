//! Was zuletzt gerechnet wurde, bleibt eine Weile liegen: Nachbarn, Netze, Strahlen und Figuren fragen oft dasselbe.
use super::{Body, Column, Sheet};
use crate::cell::Key;
use glam::IVec2;
use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Mutex, PoisonError},
};

/// So viele Stücke, Blätter und einzelne Stellen, bevor die Hälfte geht, nach der am längsten niemand fragte
const BODIES: usize = 3000;
const SHEETS: usize = 1500;
const COLUMNS: usize = 60_000;

struct Shelf<K, V> {
    all: HashMap<K, (V, u64)>,
    turn: u64,
    most: usize,
}
impl<K: Copy + Eq + Hash, V: Clone> Shelf<K, V> {
    fn new(most: usize) -> Self {
        Self { all: HashMap::new(), turn: 0, most }
    }
    fn get(&mut self, k: &K) -> Option<V> {
        self.turn += 1;
        let v = self.all.get_mut(k)?;
        v.1 = self.turn;
        Some(v.0.clone())
    }
    fn put(&mut self, k: K, v: V) {
        self.turn += 1;
        self.all.insert(k, (v, self.turn));
        if self.all.len() > self.most {
            let mut ages: Vec<u64> = self.all.values().map(|v| v.1).collect();
            let half = ages.len() / 2;
            let (_, old, _) = ages.select_nth_unstable(half);
            let old = *old;
            self.all.retain(|_, v| v.1 >= old);
        }
    }
}
pub struct Keep {
    bodies: Mutex<Shelf<Key, Arc<Body>>>,
    sheets: Mutex<Shelf<(u8, IVec2), Arc<Sheet>>>,
    columns: Mutex<Shelf<IVec2, Column>>,
}
impl Default for Keep {
    fn default() -> Self {
        Self {
            bodies: Mutex::new(Shelf::new(BODIES)),
            sheets: Mutex::new(Shelf::new(SHEETS)),
            columns: Mutex::new(Shelf::new(COLUMNS)),
        }
    }
}
/// Gerechnet wird ohne das Schloss. Fragen zwei zugleich, rechnen beide dasselbe
fn ask<K: Copy + Eq + Hash, V: Clone>(s: &Mutex<Shelf<K, V>>, k: K, make: impl FnOnce() -> V) -> V {
    if let Some(v) = s.lock().unwrap_or_else(PoisonError::into_inner).get(&k) {
        return v;
    }
    let v = make();
    s.lock().unwrap_or_else(PoisonError::into_inner).put(k, v.clone());
    v
}
impl Keep {
    pub fn body(&self, k: Key, make: impl FnOnce() -> Body) -> Arc<Body> {
        ask(&self.bodies, k, || Arc::new(make()))
    }
    pub fn sheet(&self, level: u8, at: IVec2, make: impl FnOnce() -> Sheet) -> Arc<Sheet> {
        ask(&self.sheets, (level, at), || Arc::new(make()))
    }
    pub fn column(&self, at: IVec2, make: impl FnOnce() -> Column) -> Column {
        ask(&self.columns, at, make)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_nobody_asks_for_goes_first() {
        let mut s = Shelf::new(8);
        for k in 0..8 {
            s.put(k, k);
        }
        assert_eq!(s.get(&0), Some(0));
        s.put(8, 8);
        assert!(s.get(&0).is_some() && s.get(&8).is_some() && s.get(&1).is_none());
        assert!(s.all.len() <= 8);
    }
}
