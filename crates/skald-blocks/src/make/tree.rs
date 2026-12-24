//! Bäume und was sonst auf dem Boden wächst.
use super::{Grid, Maker, Sheet};
use crate::{
    cell::{AIR, Cell, EDGE},
    desc::{TreeDesc, TreeForm, check},
    noise::{Dice, flat},
    stock::Stock,
};
use glam::{DVec2, IVec2, IVec3};

/// In jedem Feld dieser Kante steht höchstens ein Baum
const FIELD: i32 = 6;
/// So weit reicht ein Baum zur Seite und nach oben
pub const REACH: IVec3 = IVec3::new(check::CROWN, check::TALL + check::CROWN, check::CROWN);
/// So breit ist ein Fleck mit Blumen, in Metern
const PATCH: f64 = 9.0;

pub struct Tree {
    log: Cell,
    leaves: Cell,
    desc: TreeDesc,
}
impl Tree {
    pub fn new(d: &TreeDesc, stock: &Stock) -> Self {
        Self { log: stock.or_air(&d.log), leaves: stock.or_air(&d.leaves), desc: d.clone() }
    }
    /// `foot`: der unterste Block des Stamms
    fn grow(&self, g: &mut Grid, foot: IVec3, dice: &mut Dice) {
        let d = &self.desc;
        let (tall, r) = (dice.between(d.tall[0], d.tall[1]), d.crown);
        let top = foot + IVec3::Y * (tall - 1);
        let air = |c: Cell| c.is_air();
        let leaf = |g: &mut Grid, p: IVec3| g.put(p, self.leaves, air);
        match d.form {
            TreeForm::Bare => {}
            TreeForm::Round => {
                let wide = r as f32 + 0.35;
                for o in ball(r) {
                    // Außen fehlt hier und da ein Blatt
                    let far = o.as_vec3().length();
                    if far <= wide && (far < wide - 0.9 || dice.next() < 0.75) {
                        leaf(g, top + o);
                    }
                }
            }
            TreeForm::Wide => {
                for o in ball(r).filter(|o| o.y == 0 || o.y == 1) {
                    let far = IVec2::new(o.x, o.z).as_vec2().length() + o.y as f32 * 1.6;
                    if far <= r as f32 + 0.3 {
                        leaf(g, top + o);
                    }
                }
            }
            TreeForm::Cone => {
                // Von oben nach unten breiter, jede zweite Schicht springt zurück
                for k in 0..tall - 1 {
                    let w = ((k + 1) / 2 - k % 2 * (k / 4).min(1)).clamp(0, r);
                    for o in ball(w).filter(|o| o.y == 0 && o.x.abs() + o.z.abs() <= w + w / 2) {
                        leaf(g, top + o + IVec3::Y * (1 - k));
                    }
                }
            }
        }
        for y in 0..tall {
            g.put(foot + IVec3::Y * y, self.log, |c| c.is_air() || c == self.leaves);
        }
    }
}
fn ball(r: i32) -> impl Iterator<Item = IVec3> {
    (-r..=r).flat_map(move |y| (-r..=r).flat_map(move |z| (-r..=r).map(move |x| IVec3::new(x, y, z))))
}

impl Maker {
    pub(super) fn plant(&self, g: &mut Grid) {
        let field = |x: i32| x.div_euclid(FIELD);
        let (lo, hi) = (g.lo - REACH, g.lo + g.key.size() + REACH);
        for z in field(lo.z)..=field(hi.z) {
            for x in field(lo.x)..=field(hi.x) {
                let mut dice = Dice::new(IVec3::new(x, 0, z), self.seed ^ 0x61);
                let p = IVec2::new(x, z) * FIELD + IVec2::new(dice.between(0, 4), dice.between(0, 4));
                let pick = dice.next();
                let c = self.column(p.x, p.y);
                let Some((k, _)) = self.soils[c.biome as usize].trees.iter().find(|t| pick < t.1) else { continue };
                let foot = IVec3::new(p.x, c.y + 1, p.y);
                let t = &self.trees[*k];
                let fits = c.y >= self.desc.sea + 1 && g.meets(foot - REACH.with_y(0), foot + REACH);
                if fits && !self.is_open(foot - IVec3::Y, &c) {
                    t.grow(g, foot, &mut dice);
                }
            }
        }
    }
    /// Gras, Blumen, Pilze auf jedem Block, der noch Boden ist
    pub(super) fn strew(&self, g: &mut Grid, land: &Sheet) {
        for z in 0..EDGE {
            for x in 0..EDGE {
                let c = land.at(x, z);
                let soil = &self.soils[c.biome as usize];
                let p = IVec3::new(g.lo.x + x, c.y + 1, g.lo.z + z);
                if c.y < self.desc.sea + 1 || soil.plants.is_empty() || g.get(p) != Some(AIR) {
                    continue;
                }
                let ground = p - IVec3::Y;
                // Liegt der Boden im Stück darunter, steht er hier nicht: dann noch einmal fragen, ob er offen ist
                let there = g.get(ground).map_or_else(|| !self.is_open(ground, c), |b| b == soil.top);
                if !there {
                    continue;
                }
                let mut dice = Dice::new(p.with_y(0), self.seed ^ 0x71);
                for (k, (cell, share, patchy)) in soil.plants.iter().enumerate() {
                    let at = DVec2::new(p.x as f64, p.z as f64) / PATCH;
                    let dense = (flat(at, self.seed ^ (0x80 + k as u32)) * 3.0 - 0.4).clamp(0.0, 1.0) * 3.0;
                    if dice.next() < share * (1.0 + (dense - 1.0) * patchy) {
                        g.put(p, *cell, |c| c.is_air());
                        break;
                    }
                }
            }
        }
    }
}
