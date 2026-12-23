//! Risse im Band: welche Bindungen klafften und wie weit, ein Eintrag je Änderung. Vor dem ersten war alles heil.
use crate::world::{hurt_of, levels};
use std::{
    collections::{BTreeMap, VecDeque},
    iter::empty,
};

/// Die Risse eines Dings
#[derive(Default)]
pub(super) struct Slits(VecDeque<(f32, Box<[(u32, u8)]>)>);
impl Slits {
    pub fn add(&mut self, t: f32, new: impl Iterator<Item = (u32, u8)> + Clone) {
        let old = self.at(f32::MAX);
        if !new.clone().eq(old.iter().copied()) {
            self.0.push_back((t, new.collect()));
        }
    }
    pub fn at(&self, t: f32) -> &[(u32, u8)] {
        let k = self.0.partition_point(|k| k.0 <= t);
        k.checked_sub(1).map_or(&[][..], |k| &self.0[k].1[..])
    }
    /// Was nur noch vor `old` galt, wird nicht mehr gebraucht
    pub fn forget(&mut self, old: f32) {
        while self.0.get(1).is_some_and(|k| k.0 < old) {
            self.0.pop_front();
        }
        if self.0.front().is_some_and(|k| k.0 < old && k.1.is_empty()) {
            self.0.pop_front();
        }
    }
    /// Was nach `t` kam, war falsch
    pub fn undo(&mut self, t: f32) {
        while self.0.back().is_some_and(|k| k.0 > t) {
            self.0.pop_back();
        }
    }
    pub fn bytes(&self) -> usize {
        self.0.iter().map(|k| size_of_val(k) + size_of_val(&*k.1)).sum()
    }
}
/// Dinge, die noch ganz sind und doch schon klaffen, nach Nummer
#[derive(Default)]
pub(super) struct Cracks(BTreeMap<u32, Slits>);
impl Cracks {
    pub fn record(&mut self, now: f32, old: f32, list: &BTreeMap<u32, Vec<f32>>) {
        for (id, s) in &mut self.0 {
            if !list.contains_key(id) {
                s.add(now, empty());
            }
        }
        for (id, hurt) in list {
            let new = levels((0u32..).zip(hurt.iter().copied()));
            if let Some(s) = self.0.get_mut(id) {
                s.add(now, new);
            } else if new.clone().next().is_some() {
                self.0.entry(*id).or_default().add(now, new);
            }
        }
        self.0.values_mut().for_each(|s| s.forget(old));
        self.0.retain(|_, s| !s.0.is_empty());
    }
    /// Schäden zur Zeit `t`, wie die Welt sie sich merkt
    pub fn at(&self, t: f32) -> BTreeMap<u32, Vec<f32>> {
        let one = |(id, s): (&u32, &Slits)| {
            let all = s.at(t);
            let mut hurt = vec![0.0; all.iter().map(|o| o.0 as usize + 1).max()?];
            all.iter().for_each(|o| hurt[o.0 as usize] = hurt_of(o.1));
            Some((*id, hurt))
        };
        self.0.iter().filter_map(one).collect()
    }
    pub fn undo(&mut self, t: f32) {
        self.0.values_mut().for_each(|s| s.undo(t));
        self.0.retain(|_, s| !s.0.is_empty());
    }
    pub fn bytes(&self) -> usize {
        self.0.values().map(Slits::bytes).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_crack_opens_wider_and_closes() {
        let mut c = Cracks::default();
        let hurt = |h: f32| BTreeMap::from([(7, vec![0.0, h, 0.1])]);
        c.record(1.0, 0.0, &hurt(0.2));
        assert!(c.0.is_empty(), "a scratch is no crack");
        c.record(2.0, 0.0, &hurt(0.4));
        c.record(3.0, 0.0, &hurt(0.4));
        c.record(4.0, 0.0, &hurt(0.9));
        c.record(5.0, 0.0, &BTreeMap::new());
        let at = |c: &Cracks, t: f32| c.at(t).get(&7).map_or(0.0, |h| h[1]);
        assert!(at(&c, 1.9) == 0.0 && (at(&c, 3.5) - 0.4).abs() < 0.04 && at(&c, 4.5) > 0.85 && at(&c, 5.0) == 0.0);
        assert_eq!(c.0[&7].0.len(), 3);
        c.undo(4.5);
        assert!(at(&c, 9.0) > 0.85);
        c.record(6.0, 5.5, &BTreeMap::new());
        c.record(9.0, 8.0, &BTreeMap::new());
        assert!(c.0.is_empty() && c.bytes() == 0);
    }
}
