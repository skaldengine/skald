//! Erze: runde Nester im Fels.
use super::{Grid, Maker};
use crate::{cell::Cell, desc::OreDesc, noise::Dice, stock::Stock};
use glam::IVec3;

/// Kante eines Würfels, in dem die Nester gezählt werden, und so weit reicht eines höchstens
const CUBE: i32 = 16;
const REACH: i32 = 3;

pub struct Ore {
    cell: Cell,
    within: Cell,
    desc: OreDesc,
    /// Halbmesser zum Quadrat
    wide: f32,
}
impl Ore {
    pub fn new(d: &OreDesc, stock: &Stock, rock: Cell) -> Self {
        let within = if d.within.is_empty() { rock } else { stock.or_air(&d.within) };
        // Kugel mit so vielen Blöcken: 4/3 π r³. Nur bis zu 2,5 m, dann passt sie in ihren Rand
        let mut r = 0.5;
        while r < 2.5 && 4.189 * r * r * r < d.size as f32 {
            r += 0.05;
        }
        Self { cell: stock.or_air(&d.block), within, desc: d.clone(), wide: r * r }
    }
}
impl Maker {
    pub(super) fn sprinkle(&self, g: &mut Grid) {
        let cube = |p: IVec3| p.div_euclid(IVec3::splat(CUBE));
        let (a, b) = (cube(g.lo - REACH), cube(g.lo + g.key.size() - 1 + REACH));
        for (k, o) in self.ores.iter().enumerate() {
            for y in a.y..=b.y {
                for z in a.z..=b.z {
                    for x in a.x..=b.x {
                        let c = IVec3::new(x, y, z);
                        let mut dice = Dice::new(c, self.seed ^ (0x700 + k as u32));
                        let n = (o.desc.nests + dice.next()) as i32;
                        for _ in 0..n {
                            let at = [0; 3].map(|_| dice.between(0, CUBE - 1));
                            let (at, skew) = (c * CUBE + IVec3::from(at), dice.next());
                            if (o.desc.from..=o.desc.to).contains(&at.y) {
                                nest(g, o, at, skew);
                            }
                        }
                    }
                }
            }
        }
    }
}
fn nest(g: &mut Grid, o: &Ore, at: IVec3, skew: f32) {
    if !g.meets(at - REACH, at + REACH) {
        return;
    }
    for y in -REACH..=REACH {
        for z in -REACH..=REACH {
            for x in -REACH..=REACH {
                let d = IVec3::new(x, y, z);
                let v = d.as_vec3();
                // Etwas schief, damit nicht jedes gleich aussieht
                let far = v.length_squared() + (skew - 0.5) * v.x * v.z * 0.8;
                if far <= o.wide {
                    g.put(at + d, o.cell, |c| c == o.within);
                }
            }
        }
    }
}
