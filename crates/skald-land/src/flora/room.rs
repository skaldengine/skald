use super::{Flora, Kind, Plant};
use crate::{
    desc::{PlantDesc, SplineKind},
    land::Land,
    mask::patch,
    noise::fbm,
};
use glam::Vec2;

const PATH: f32 = 0.6;
const STEPS: f32 = 127.5;

impl PlantDesc {
    fn middling(&self) -> f32 {
        ((self.scale[0] + self.scale[1]) * 0.5).max(0.05)
    }
    fn broadest(&self) -> f32 {
        self.girth[0].max(self.girth[1]) * (1.0 + self.spread.max(0.0))
    }
    pub fn berth(&self) -> f32 {
        self.crown() * self.middling()
    }
    pub fn crown(&self) -> f32 {
        let guess = || {
            if self.mesh && self.collide > 0.0 {
                return self.collide;
            }
            let most = if self.collide > 0.0 { self.collide * 14.0 } else { 2.0 };
            (self.spacing * 0.3 / self.middling()).min(most)
        };
        self.crown.unwrap_or_else(guess).max(self.collide)
    }
}
impl Kind {
    pub(super) fn group(&self, p: Vec2) -> f32 {
        let wide = patch(p, self.desc.spacing * 7.0, 0.42, self.seed);
        if wide <= 0.0 {
            return 0.0;
        }
        wide * (0.45 + 1.35 * patch(p, self.desc.spacing * 2.3, 0.5, self.seed ^ 0x3C1))
    }
    pub(super) fn close(&self) -> f32 {
        0.62 - 0.27 * self.desc.clump.clamp(0.0, 1.0)
    }
    pub(super) fn stature(&self, p: Vec2, luck: f32, chance: f32) -> f32 {
        let d = &self.desc;
        let mut old = luck * 0.65 + self.grove(p, 0xA6E) * 0.35;
        if d.young > 0.0 {
            old = old.powf(1.0 + 3.0 * d.young.min(1.0));
        }
        let edge = 0.72 + 0.28 * (chance / self.share.max(1e-3)).clamp(0.0, 1.0);
        (d.scale[0] + (d.scale[1] - d.scale[0]) * old) * edge
    }
    pub(super) fn grove(&self, p: Vec2, what: u32) -> f32 {
        (0.5 + 0.9 * fbm(p / (self.desc.spacing * 9.0), self.seed ^ what, 2, 0.5, 0.0)).clamp(0.0, 1.0)
    }
}
impl Flora {
    pub fn crown(&self, p: &Plant) -> f32 {
        self.reach(p.kind as usize, p.scale, p.girth)
    }
    pub fn reach(&self, k: usize, scale: f32, girth: f32) -> f32 {
        let k = &self.kinds[k];
        let same = k.desc.girth == [1.0; 2] && k.desc.spread == 0.0;
        k.crown * scale * if same { 1.0 } else { (girth * STEPS).round().min(255.0) / STEPS }
    }
    pub fn widest(&self, k: usize) -> f32 {
        let (k, d) = (&self.kinds[k], &self.kinds[k].desc);
        k.crown * d.scale[0].max(d.scale[1]) * d.broadest()
    }
    pub(super) fn free(&self, land: &Land, k: usize, p: Vec2, height: f32, scale: f32) -> bool {
        let kind = &self.kinds[k];
        let scale = if kind.desc.mesh { scale * kind.desc.broadest() } else { scale };
        let (trunk, crown) = (kind.desc.collide * scale, kind.crown * scale);
        for l in land.beside(p, crown.max(land.verge() + trunk)).filter(|l| !l.bare()) {
            let own = l.desc.clear + trunk;
            let gap = match l.kind {
                SplineKind::River => trunk,
                SplineKind::Road => crown.max(l.desc.shoulder() * 0.5 + own),
                _ if l.widest > 0.0 => (crown * PATH).max(l.desc.shoulder() * 0.5 + own),
                _ => (crown * PATH).max(own),
            };
            if let Some(n) = l.way.within(p, l.widest * 0.5 + gap)
                && n.away < l.way.at(n.s).width * 0.5 + gap
                && !(kind.wade > 0.0 && l.river.is_some())
            {
                return false;
            }
        }
        land.water(p).is_none_or(|w| height > w - kind.wade) && !land.open(p)
    }
}
