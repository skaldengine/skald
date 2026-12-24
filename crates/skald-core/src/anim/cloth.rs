//! Umhang und Röcke: Knochen, Körper und Umgebung für `skald_body::cloth` und wieder zurück.
use super::{
    animator::{Animator, Frame},
    math::turn_to,
    rig::{Limb, Rig, Sheet},
};
use glam::{Quat, Vec3, Vec3A};
use skald_body::cloth::{Cloth, ClothDesc, Cone, Env, Net};

/// Bewegter Zustand einer Haarkette an Tieren und freien Körpern
#[derive(Clone, Debug, Default)]
pub(super) struct SheetSim {
    /// Lage des Elternknochens im letzten Bild
    pub at: (Quat, Vec3),
    pub p: Vec<Vec3>,
    pub old: Vec<Vec3>,
}
/// Eine Stoffbahn dieser Figur: wie sie ist und wo sie hängt
#[derive(Clone, Debug, Default)]
pub(super) struct Drape {
    pub desc: ClothDesc,
    pub cloth: Cloth,
}
/// Körperteile, an denen Stoff anliegt
const PARTS: usize = 10;
/// Ab hier sind es die Arme
const ARMS: usize = 6;

impl Sheet {
    /// Zuschnitt aus der Ruhelage der Knochen, unten mit einer Reihe mehr
    pub(super) fn cut(&mut self, bind: &[Vec3], body: &[Cone; PARTS]) {
        let at = |c: usize, r: usize| {
            let b = |r: usize| bind[self.bones[c * self.rows + r]];
            let last = self.rows - 1;
            match r {
                r if r <= last => b(r),
                _ if last == 0 => b(0) + (b(0) - bind[self.parent]).normalize_or(Vec3::NEG_Y) * 0.1,
                _ => b(last) * 2.0 - b(last - 1),
            }
        };
        let rest: Vec<Vec3> =
            (0..self.cols).flat_map(|c| (0..=self.rows).map(move |r| (c, r))).map(|(c, r)| at(c, r)).collect();
        // Liegt der Stoff in Ruhe enger an, als der Körper hier dick geschätzt ist, gilt der Stoff
        self.slim = body.map(|b| {
            let gap = rest.iter().map(|p| b.gap(*p)).fold(f32::MAX, f32::min) - 0.01;
            (1.0 + gap.min(0.0) / b.ra.max(b.rb).max(1e-3)).max(0.45)
        });
        let rest = rest.into_iter().map(|p| p - bind[self.parent]).collect();
        self.net = Net::new(rest, self.cols, self.rows + 1, self.closed).into();
    }
}
/// Rumpf, Beine und Arme. `at`: Ort und Drehung eines Knochens, `u`: Meter je Meter bei 1,80 m
pub(super) fn body(rig: &Rig, at: impl Fn(usize) -> (Quat, Vec3), u: f32) -> [Cone; PARTS] {
    let [hi, _, ci, ni, _] = rig.spine;
    let p = |b: usize| at(b).1;
    let part = |a: usize, b: usize, ra: f32, rb: f32| Cone::new(p(a), p(b), ra * u, rb * u);
    let low = p(hi) - at(hi).0 * Vec3::Y * 0.04 * u;
    let two = |l: &Limb, r: [f32; 3]| [part(l.a, l.b, r[0], r[1]), part(l.b, l.c, r[1], r[2])];
    let ([a, b], [c, d]) = (two(&rig.leg[0], [0.105, 0.078, 0.06]), two(&rig.leg[1], [0.105, 0.078, 0.06]));
    let ([e, f], [g, h]) = (two(&rig.arm[0], [0.075, 0.06, 0.05]), two(&rig.arm[1], [0.075, 0.06, 0.05]));
    let trunk = Cone::new(low, p(ci), 0.165 * u, 0.168 * u);
    [trunk, part(ci, ni, 0.17, 0.15), a, b, c, d, e, f, g, h]
}
/// Halb aufgerichtet, sobald der Körper sich über etwa 30° neigt. Die Blickrichtung bleibt.
fn half_upright(q: Quat) -> Quat {
    let turn = Quat::from_xyzw(0.0, q.y, 0.0, q.w);
    // cos² der halben Neigung: 1 = aufrecht, 0.5 = waagrecht, 0 = kopfüber. Dort gibt es keine Blickrichtung mehr.
    let l = turn.length_squared();
    let part = 0.5 * ((0.93 - l) / 0.25).clamp(0.0, 1.0) * ((l - 0.2) / 0.2).clamp(0.0, 1.0);
    if part > 0.0 { q.slerp(turn.normalize(), part) } else { q }
}
/// Drehungen der Knochen aus der Lage der Punkte ablesen
fn write(s: &Sheet, p: &[Vec3A], global: &mut [(Quat, Vec3)]) {
    let (cols, rows) = (s.cols, s.rows + 1);
    for c in 0..cols {
        let (l, m) = if s.closed {
            ((c + cols - 1) % cols, (c + 1) % cols)
        } else {
            (c.saturating_sub(1), (c + 1).min(cols - 1))
        };
        for r in 0..s.rows {
            let (id, left, right) = (c * rows + r, l * rows + r, m * rows + r);
            let now = (p[id + 1] - p[id], p[right] - p[left]);
            let rest = (s.net.rest[id + 1] - s.net.rest[id], s.net.rest[right] - s.net.rest[left]);
            global[s.bones[c * s.rows + r]] = (turn_to((now.0.into(), now.1.into()), rest), p[id].into());
        }
    }
}

impl Animator {
    /// `[cloth.<name>]` aus der Datei der Figur, ein Eintrag je Bahn
    pub fn dress(&mut self, desc: &std::collections::BTreeMap<String, ClothDesc>) {
        for (s, d) in self.rig.sheets.iter().zip(&mut self.drapes) {
            d.desc = desc.get(&s.name).copied().unwrap_or_default();
        }
    }
    pub(super) fn cloth(&mut self, f: &Frame) {
        if f.rig.sheets.is_empty() {
            return;
        }
        if f.i.bare {
            // Sieht später doch jemand hin, fängt der Stoff dort an, wo der Körper dann steht
            self.drapes.iter_mut().for_each(|d| d.cloth.reset());
            return;
        }
        let parts = body(f.rig, |b| self.global[b], f.u);
        let calm = f.i.afloat;
        for (s, d) in f.rig.sheets.iter().zip(&mut self.drapes) {
            if self.fresh {
                d.cloth.reset();
            }
            let at = self.global[s.parent];
            let mut body = parts;
            body.iter_mut().zip(&s.slim).for_each(|(b, k)| (b.ra, b.rb) = (b.ra * k, b.rb * k));
            // Arme hängen neben einem Rock, nie darunter
            body[ARMS..].iter_mut().for_each(|b| b.outside = s.closed);
            let e = Env {
                dt: f.dt,
                at,
                scale: f.i.scale,
                unit: f.u,
                drape: if !s.closed && f.rig.spine.contains(&s.parent) { half_upright(at.0) } else { at.0 },
                body: &body,
                wind: f.i.wind * (0.75 + 0.25 * (self.time * 2.3).sin()),
                gravity: Vec3::NEG_Y * (9.81 - 9.3 * calm),
                drag: 3.0 * calm,
                ground: f.ground,
                detail: (1.0 - 0.9 * f.i.coarse) * (1.0 - 0.5 * f.i.coarse),
            };
            d.cloth.step(&s.net, &d.desc, &e);
            write(s, &d.cloth.p, &mut self.global);
        }
    }
}
