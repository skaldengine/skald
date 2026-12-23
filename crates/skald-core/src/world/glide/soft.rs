//! Zwischen zwei Schritten: Trümmer und Stoffe, die keine eigenen Dinge sind.
use super::JUMP;
use crate::{
    soft::{Cloth, Dq},
    world::{World, wreck::Block},
};
use glam::Vec3;
use std::collections::BTreeMap;

/// Punkte aller Stoffe an einem Schritt
pub(super) type Folds = Vec<(u32, Vec<Vec3>)>;

/// Wie es wirklich ist, solange etwas anderes zu sehen ist
#[derive(Default)]
pub(super) struct Loose {
    /// Ding und Klumpen, dazu wo er gerade zu sehen ist
    blocks: Vec<(u32, Block, crate::world::Lie)>,
    cloths: Vec<(u32, Vec<Vec3>, Vec<Dq>)>,
}
pub(super) fn folds(list: &BTreeMap<u32, Cloth>) -> Folds {
    list.iter().map(|(id, c)| (*id, c.p.clone())).collect()
}
impl World {
    /// Trümmer wissen selbst, wo sie einen Schritt vorher waren, Stoffe stehen in `from`
    pub(super) fn glide_loose(&mut self, from: &Folds, k: f32, last: Option<&Loose>) -> Loose {
        let mut out = Loose::default();
        for (id, w) in &mut self.wrecks.list {
            let start = out.blocks.len();
            for b in w.moving() {
                let far = b.prev.0.distance_squared(b.at.0) > JUMP * JUMP;
                let k = if far { 1.0 } else { k };
                let at = (b.prev.0.lerp(b.at.0, k), b.prev.1.slerp(b.at.1, k));
                out.blocks.push((*id, b, at));
            }
            for (_, b, at) in &out.blocks[start..] {
                let old = last.and_then(|l| {
                    let k = l.blocks.binary_search_by_key(&(*id, b.nr), |x| (x.0, x.1.nr)).ok()?;
                    Some(l.blocks[k].2)
                });
                w.lay(&Block { nr: b.nr, at: *at, prev: old.unwrap_or(*at) });
            }
        }
        for (id, c) in &mut self.cloths.list {
            let Ok(o) = from.binary_search_by_key(id, |f| f.0) else { continue };
            let old = &from[o].1;
            let (Some(a), Some(b)) = (old.first(), c.p.first()) else { continue };
            if old.len() != c.p.len() || a.distance_squared(*b) > JUMP * JUMP || *old == c.p {
                continue;
            }
            let p = old.iter().zip(&c.p).map(|(a, b)| a.lerp(*b, k)).collect();
            let bones = std::mem::take(&mut c.bones);
            out.cloths.push((*id, std::mem::replace(&mut c.p, p), bones));
            c.show();
        }
        out
    }
    pub(super) fn settle_loose(&mut self, l: &mut Loose) {
        for (id, b, _) in &l.blocks {
            if let Some(w) = self.wrecks.list.get_mut(id) {
                w.lay(b);
            }
        }
        for (id, p, bones) in l.cloths.drain(..) {
            if let Some(c) = self.cloths.list.get_mut(&id).filter(|c| c.p.len() == p.len()) {
                (c.p, c.bones) = (p, bones);
            }
        }
    }
}
