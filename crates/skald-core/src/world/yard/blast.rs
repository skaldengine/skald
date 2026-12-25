use super::Stir;
use crate::{
    phys::Sight,
    world::{CHAR, Event, World},
};
use glam::{Vec3, Vec3Swizzles};
use serde::Deserialize;
use skald_land::Dig;

#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Blast {
    pub pos: Vec3,
    pub radius: f32,
    pub power: f32,
    pub lift: f32,
    pub cover: bool,
    pub soft: bool,
    pub figures: bool,
    pub crater: f32,
}
const WIDTH: f32 = 2.2;
const RIM: f32 = 0.25;
impl Default for Blast {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            radius: 5.0,
            power: 600.0,
            lift: 0.35,
            cover: true,
            soft: false,
            figures: true,
            crater: 0.0,
        }
    }
}
impl Blast {
    pub fn at(&self, p: Vec3) -> (f32, Vec3) {
        let d = p - self.pos;
        let k = (1.0 - d.length() / self.radius).max(0.0);
        (self.power * k * k.sqrt(), (d.normalize_or(Vec3::Y) + Vec3::Y * self.lift).normalize())
    }
}

impl World {
    pub fn blast(&mut self, b: &Blast) {
        self.crater(b);
        if !b.soft {
            self.blast_wrecks(b);
        }
        self.phys.blast(b);
        self.blast_cloths(b);
        let mut hit = vec![];
        for e in self.entities.of(CHAR).filter(|e| b.figures && e.visible) {
            let Some(c) = &e.char else { continue };
            let s = e.scale.x;
            let way = e.pos + Vec3::Y * c.desc.height * s * 0.5 - b.pos;
            let sight = Sight { loose: false, ignore: e.id, ..Default::default() };
            let hidden = || self.phys.see(b.pos, way.normalize_or(Vec3::Y), way.length() - 0.3, &sight).is_some();
            if way.length() < b.radius && !(b.cover && hidden()) {
                let (p, dir) = b.at(b.pos + way);
                let impulse = p * c.desc.height * c.desc.radius * 2.0 * s * s;
                let speed = impulse / (c.desc.weight * s * s * s);
                hit.push(Stir::Bump { who: e.id, by: 0, pos: b.pos + way - dir * 0.2, dir, speed, impulse });
            }
        }
        for h in &hit {
            if let Stir::Bump { who, pos, dir, impulse, .. } = *h {
                self.stagger(who, dir * impulse, pos);
            }
        }
        self.events.extend(hit.into_iter().map(Event::Stir));
    }
    fn crater(&mut self, b: &Blast) {
        if b.crater <= 0.0 || self.scape.is_none() {
            return;
        }
        let radius = (b.crater * WIDTH).clamp(0.3, 40.0);
        let near = 1.0 - (b.pos.y - self.ground(b.pos.x, b.pos.z)).abs() / radius;
        if near > 0.0 {
            let d = Dig { rim: RIM, ..Dig::new(b.pos.xz(), radius, b.crater * near) };
            if let Err(e) = self.dig(d) {
                log::warn!("this explosion leaves no crater: {e:#}");
            }
        }
    }
}
