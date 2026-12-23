//! Stoffe und weiche Körper im Band: die Lage ihrer Punkte in 6 Byte je Punkt, nur wenn sich etwas rührt.
use super::RATE;
use crate::soft::{Cloth, Dq};
use glam::Vec3;
use std::collections::{BTreeMap, VecDeque};

const FINE: f32 = 65535.0;

/// Punkte in Schritten eines 65535stels ihres Kastens
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fold {
    lo: Vec3,
    span: Vec3,
    p: Box<[[u16; 3]]>,
}
impl Fold {
    pub fn new(p: &[Vec3]) -> Self {
        let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let span = (hi - lo).max(Vec3::splat(1e-6));
        let one = |p: &Vec3| ((*p - lo) / span * FINE).round().to_array().map(|x| x as u16);
        Self { lo, span, p: p.iter().map(one).collect() }
    }
    fn at(&self, k: usize) -> Vec3 {
        self.lo + Vec3::from(self.p[k].map(f32::from)) / FINE * self.span
    }
    /// Zwischen zwei Lagen. Wer versetzt wurde, fliegt nicht quer durch die Szene
    pub fn mix(&self, b: &Self, u: f32) -> Vec<Vec3> {
        let far = self.p.len() != b.p.len() || self.lo.distance(b.lo) > 4.0;
        let u = if far { 0.0 } else { u };
        (0..self.p.len()).map(|k| if u > 0.0 { self.at(k).lerp(b.at(k), u) } else { self.at(k) }).collect()
    }
}
#[derive(Default)]
struct Sheet {
    keys: VecDeque<(f32, Fold)>,
    torn: VecDeque<(f32, Box<[u32]>)>,
}
impl Sheet {
    fn at(&self, t: f32) -> Option<(Vec<Vec3>, Vec<u32>)> {
        let k = self.keys.partition_point(|f| f.0 <= t);
        let a = self.keys.get(k.saturating_sub(1))?;
        let b = self.keys.get(k).filter(|_| k > 0).unwrap_or(a);
        // Hing es lange still, begann es sich erst im letzten Abschnitt zu rühren
        let from = a.0.max(b.0 - 1.5 / RATE);
        let u = ((t - from) / (b.0 - from).max(1e-5)).clamp(0.0, 1.0);
        let k = self.torn.partition_point(|f| f.0 <= t);
        let torn = k.checked_sub(1).map_or(vec![], |k| self.torn[k].1.to_vec());
        Some((a.1.mix(&b.1, u), torn))
    }
}
/// Was in der Gegenwart hängt, solange die Aufnahme an seiner Stelle ist
pub(super) type Hung = Vec<(u32, Vec<Vec3>, Vec<Dq>, Vec<u32>)>;

#[derive(Default)]
pub(super) struct Sheets(BTreeMap<u32, Sheet>);
impl Sheets {
    pub fn record(&mut self, now: f32, old: f32, list: &BTreeMap<u32, Cloth>) {
        for (id, c) in list.iter().filter(|c| !c.1.is_empty()) {
            let s = self.0.entry(*id).or_default();
            let new = Fold::new(&c.p);
            if s.keys.back().is_none_or(|k| k.1 != new) {
                s.keys.push_back((now, new));
            }
            if s.torn.back().map_or(&[][..], |t| &*t.1) != &c.torn[..] {
                s.torn.push_back((now, c.torn.clone().into()));
            }
        }
        self.0.retain(|id, s| {
            while s.keys.get(1).is_some_and(|k| k.0 < old) {
                s.keys.pop_front();
            }
            while s.torn.get(1).is_some_and(|k| k.0 < old) {
                s.torn.pop_front();
            }
            list.contains_key(id) || s.keys.back().is_some_and(|k| k.0 > old)
        });
    }
    pub fn knows(&self, id: u32) -> bool {
        self.0.contains_key(&id)
    }
    /// Alle Stoffe so hinhängen, wie sie zur Zeit `t` hingen
    pub fn hang(&self, t: f32, list: &mut BTreeMap<u32, Cloth>) -> Hung {
        let mut out = vec![];
        for (id, s) in &self.0 {
            let (Some(c), Some((p, torn))) = (list.get_mut(id), s.at(t)) else { continue };
            if p.len() != c.p.len() {
                continue;
            }
            let bones = std::mem::take(&mut c.bones);
            out.push((*id, std::mem::replace(&mut c.p, p), bones, std::mem::replace(&mut c.torn, torn)));
            c.show();
        }
        out
    }
    pub fn undo(&mut self, t: f32) {
        self.0.retain(|_, s| {
            while s.keys.back().is_some_and(|k| k.0 > t) {
                s.keys.pop_back();
            }
            while s.torn.back().is_some_and(|k| k.0 > t) {
                s.torn.pop_back();
            }
            !s.keys.is_empty()
        });
    }
    pub fn bytes(&self) -> usize {
        let one = |s: &Sheet| {
            let keys: usize = s.keys.iter().map(|k| size_of::<(f32, Fold)>() + size_of_val(&*k.1.p)).sum();
            keys + s.torn.iter().map(|k| size_of_val(&*k.1)).sum::<usize>()
        };
        self.0.values().map(one).sum()
    }
}
