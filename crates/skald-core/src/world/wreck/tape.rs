use super::{Bind, Chip, Lump, NONE, Wreck, debris::FADE, hurt_of, levels};
use glam::{Quat, Vec3};
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};
use skald_asset::shatter::Shards;
use std::sync::Arc;

pub type Lie = (Vec3, Quat);
#[derive(Clone, Copy)]
pub struct Block {
    pub nr: u32,
    pub at: Lie,
    pub prev: Lie,
}

impl Wreck {
    pub fn parts(&self) -> impl ExactSizeIterator<Item = u32> {
        self.chips.iter().map(|c| c.lump)
    }
    pub fn open(&self) -> impl Iterator<Item = (u32, u8)> + Clone {
        levels(self.bonds.iter().map(|b| (b.of, b.hurt)))
    }
    pub fn lumps(&self) -> usize {
        self.clumps.len()
    }
    pub fn lies(&self) -> impl Iterator<Item = Option<(Lie, Option<f32>)>> {
        self.clumps.iter().map(|l| (!l.dead).then(|| (l.at, (l.fade > 0.0).then_some(l.fade * FADE))))
    }
    pub fn once(
        shards: &Arc<Shards>,
        model: &str,
        scale: Vec3,
        parts: &[u32],
        open: &[(u32, u8)],
        lies: impl Iterator<Item = Option<(Lie, Option<f32>)>>,
        was: Option<&Self>,
    ) -> Self {
        let lump = |(k, l): (usize, Option<(Lie, Option<f32>)>)| {
            let (at, gone) = l.unwrap_or(((Vec3::ZERO, Quat::IDENTITY), Some(FADE)));
            let prev = was.and_then(|w| w.clumps.get(k)).filter(|p| !p.dead).map_or(at, |p| p.at);
            let fade = (gone.unwrap_or(0.0) / FADE).clamp(0.0, 1.0);
            Lump {
                body: RigidBodyHandle::invalid(),
                fixed: false,
                at,
                prev,
                count: 1,
                calm: 0.0,
                fade,
                born: 0.0,
                wait: f32::MAX,
                dead: l.is_none(),
                laid: false,
            }
        };
        let clumps: Vec<Lump> = lies.enumerate().map(lump).collect();
        let chip = |l: &u32| Chip {
            body: ColliderHandle::invalid(),
            lump: if (*l as usize) < clumps.len() { *l } else { NONE },
            mass: 0.0,
            anchor: false,
        };
        let chips = parts.iter().map(chip).collect();
        let (shards, model) = (shards.clone(), model.to_string());
        let bonds = open.iter().map(|o| Bind { of: o.0, hurt: hurt_of(o.1) }).collect();
        let (lift, creaked, kind, busy, slick) = (vec![], 0.0, 0, 0, 0.0);
        let (truss, fall) = Default::default();
        Self { shards, model, scale, chips, bonds, clumps, kind, busy, slick, lift, creaked, truss, fall }
    }
    pub fn moving(&self) -> impl Iterator<Item = Block> {
        let on = (0u32..).zip(&self.clumps).filter(|(_, l)| !l.dead && l.at != l.prev);
        on.map(|(nr, l)| Block { nr, at: l.at, prev: l.prev })
    }
    pub fn lay(&mut self, s: &Block) {
        if let Some(l) = self.clumps.get_mut(s.nr as usize) {
            (l.at, l.prev) = (s.at, s.prev);
        }
    }
}
