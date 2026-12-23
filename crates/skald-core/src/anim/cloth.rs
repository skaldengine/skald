//! Umhang und Röcke als Punktnetz mit Kollision am Körper.
use super::{
    animator::{Animator, Frame},
    math::turn_to,
    rig::{Rig, Sheet},
};
use glam::{Quat, Vec3};

/// Bewegter Zustand einer Stoffbahn oder Haarkette
#[derive(Clone, Debug, Default)]
pub(super) struct SheetSim {
    /// Lage des Elternknochens im letzten Bild
    pub at: (Quat, Vec3),
    pub p: Vec<Vec3>,
    pub old: Vec<Vec3>,
}
/// Körperteil als Kapsel: Anfang, Ende, Radius
type Capsule = (Vec3, Vec3, f32);

/// Eine Stoffbahn und wo sie in diesem Bild hängt. Punkte liegen spaltenweise, unten mit einer Reihe mehr als Knochen.
struct Hang<'a> {
    rig: &'a Rig,
    s: &'a Sheet,
    scale: f32,
    at: (Quat, Vec3),
    /// Drehung, um die der Stoff schwingen darf. Umhang und Haar: halb mit dem Rumpf geneigt, halb im Lot
    drape: Quat,
    cols: usize,
    rows: usize,
}
impl Hang<'_> {
    fn id(&self, c: usize, r: usize) -> usize {
        c * self.rows + r
    }
    fn split(&self, k: usize) -> (usize, usize) {
        (k / self.rows, k % self.rows)
    }
    /// Ruhelage im Modell
    fn rest(&self, c: usize, r: usize) -> Vec3 {
        let bind = |r: usize| self.rig.bind[self.s.bones[c * self.s.rows + r]];
        if r < self.s.rows {
            return bind(r);
        }
        let a = bind(r - 1);
        a + (a - bind(r - 2))
    }
    /// Ruhelage in der Welt
    fn goal(&self, c: usize, r: usize) -> Vec3 {
        self.at.1 + self.at.0 * ((self.rest(c, r) - self.rig.bind[self.s.parent]) * self.scale)
    }
    /// Mitte des erlaubten Bereichs. Beugt sich der Rumpf tief, hängt der Stoff herab, statt wie ein Brett abzustehen.
    fn middle(&self, c: usize, r: usize) -> Vec3 {
        self.goal(c, 0) + self.drape * ((self.rest(c, r) - self.rest(c, 0)) * self.scale)
    }
    /// So weit darf ein Punkt von seiner Ruhelage weg, gemessen an der Stofflänge bis dorthin
    fn reach(&self) -> Vec<f32> {
        let loose = if self.s.closed { 0.75 } else { 0.85 };
        (0..self.cols * self.rows)
            .map(|k| self.split(k))
            .map(|(c, r)| self.rest(c, r).distance(self.rest(c, 0)) * self.scale * loose)
            .collect()
    }
    /// Körperbewegung auf den Stoff übertragen oder ihn neu ansetzen
    fn carry(&self, sim: &mut SheetSim, fresh: bool) {
        if sim.p.is_empty() || fresh {
            sim.p = (0..self.cols * self.rows).map(|k| self.split(k)).map(|(c, r)| self.goal(c, r)).collect();
            sim.old = sim.p.clone();
        } else {
            // Der größte Teil der Körperbewegung nimmt den Stoff mit, nur der Rest wird Schwung.
            // Ohne das schlägt der Umhang bei jedem Ausfallschritt über den Kopf.
            let turn = Quat::IDENTITY.slerp(self.at.0 * sim.at.0.inverse(), 0.7);
            let shift = (self.at.1 - sim.at.1) * 0.72;
            for q in sim.p.iter_mut().chain(&mut sim.old) {
                *q = sim.at.1 + turn * (*q - sim.at.1) + shift;
            }
        }
        sim.at = self.at;
    }
    /// Schwerkraft, Wind und Schwung. `hold`: wie weit die oberste Reihe ihrem Knochen in diesem Teilschritt folgt.
    fn fall(&self, sim: &mut SheetSim, f: &Frame, h: f32, hold: f32, time: f32) {
        for c in 0..self.cols {
            let top = self.id(c, 0);
            sim.p[top] = sim.p[top].lerp(self.goal(c, 0), hold);
            sim.old[top] = sim.p[top];
            for r in 1..self.rows {
                let id = self.id(c, r);
                let v = ((sim.p[id] - sim.old[id]) * (1.0 - 2.2 * h)).clamp_length_max(0.35 * f.u);
                let gust = f.i.wind
                    * (0.55 + 0.45 * (time * 2.3 + c as f32 * 0.7 + r as f32 * 0.5).sin())
                    * (r as f32 / self.rows as f32);
                // Luftwiderstand: Stoff bleibt hinter der Bewegung zurück
                let a =
                    Vec3::new(0.0, -9.8 + 9.3 * f.i.afloat, 0.0) + (gust - v / h.max(1e-4)) * (1.35 + 3.0 * f.i.afloat);
                let n = sim.p[id] + v + a * h * h;
                sim.old[id] = sim.p[id];
                sim.p[id] = n;
            }
        }
    }
    /// Länge der Bahnen von oben nach unten halten
    fn tie_rows(&self, p: &mut [Vec3]) {
        for c in 0..self.cols {
            for r in 1..self.rows {
                let (a, b) = (self.id(c, r - 1), self.id(c, r));
                let l = self.rest(c, r - 1).distance(self.rest(c, r)) * self.scale;
                let d = p[b] - p[a];
                let e = d * (1.0 - l / d.length().max(1e-5));
                if r == 1 {
                    p[b] -= e;
                } else {
                    p[a] += e * 0.4;
                    p[b] -= e * 0.6;
                }
            }
        }
    }
    /// Nachbarbahnen zusammenhalten
    fn tie_cols(&self, p: &mut [Vec3]) {
        let links = if self.s.closed { self.cols } else { self.cols - 1 };
        for c in 0..links {
            let next = (c + 1) % self.cols;
            for r in 1..self.rows {
                let (a, b) = (self.id(c, r), self.id(next, r));
                let l = self.rest(c, r).distance(self.rest(next, r)) * self.scale;
                let d = p[b] - p[a];
                let len = d.length().max(1e-5);
                // Zusammenschieben ist erlaubt (Falten), Dehnen nicht
                let min = l * 0.55;
                let want = if len > l {
                    l
                } else if len < min {
                    min
                } else {
                    continue;
                };
                let e = d * (1.0 - want / len) * 0.5;
                p[a] += e;
                p[b] -= e;
            }
        }
    }
    /// Punkte aus dem Körper und dem Boden schieben und in ihrem Bereich halten
    fn collide(&self, p: &mut [Vec3], f: &Frame, body: &[Capsule], reach: &[f32]) {
        for c in 0..self.cols {
            for r in 1..self.rows {
                let id = self.id(c, r);
                let p = &mut p[id];
                for part in body {
                    push_out(p, part);
                }
                let t = self.middle(c, r);
                *p = t + (*p - t).clamp_length_max(reach[id]);
                let gy = (f.ground)(p.x, p.z).0 + 0.015 * f.u;
                if p.y < gy {
                    p.y = gy;
                }
            }
        }
    }
    /// Lage der Knochen aus dem Netz ablesen
    fn write(&self, p: &[Vec3], global: &mut [(Quat, Vec3)]) {
        let cols = self.cols;
        for c in 0..cols {
            let (l, m) = if self.s.closed {
                ((c + cols - 1) % cols, (c + 1) % cols)
            } else {
                (c.saturating_sub(1), (c + 1).min(cols - 1))
            };
            for r in 0..self.s.rows {
                let id = self.id(c, r);
                let now = (p[id + 1] - p[id], p[self.id(m, r)] - p[self.id(l, r)]);
                let rest = (self.rest(c, r + 1) - self.rest(c, r), self.rest(m, r) - self.rest(l, r));
                global[self.s.bones[c * self.s.rows + r]] = (turn_to(now, rest), p[id]);
            }
        }
    }
}
/// Halb aufgerichtet, sobald der Körper sich über etwa 30° neigt. Die Blickrichtung bleibt.
fn half_upright(q: Quat) -> Quat {
    let turn = Quat::from_xyzw(0.0, q.y, 0.0, q.w);
    // cos² der halben Neigung: 1 = aufrecht, 0.5 = waagrecht, 0 = kopfüber. Dort gibt es keine Blickrichtung mehr.
    let l = turn.length_squared();
    let part = 0.5 * ((0.93 - l) / 0.25).clamp(0.0, 1.0) * ((l - 0.2) / 0.2).clamp(0.0, 1.0);
    if part > 0.0 { q.slerp(turn.normalize(), part) } else { q }
}
fn push_out(p: &mut Vec3, (a, b, rad): &Capsule) {
    let ab = *b - *a;
    let t = ((*p - *a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let q = *a + ab * t;
    let d = *p - q;
    let l = d.length();
    if l < *rad {
        *p = q + d * (*rad / l.max(1e-4));
    }
}

impl Animator {
    pub(super) fn cloth(&mut self, f: &Frame) {
        if f.i.bare {
            // Sieht später doch jemand hin, fängt der Stoff dort an, wo der Körper dann steht
            self.sheets.iter_mut().for_each(|s| s.p.clear());
            return;
        }
        let body = self.capsules(f);
        for (s, sim) in f.rig.sheets.iter().zip(&mut self.sheets) {
            let at = self.global[s.parent];
            let drape = if !s.closed && f.rig.spine.contains(&s.parent) { half_upright(at.0) } else { at.0 };
            let hang = Hang { rig: f.rig, s, scale: f.i.scale, at, drape, cols: s.cols, rows: s.rows + 1 };
            hang.carry(sim, self.fresh);
            let reach = hang.reach();
            let sub = 3;
            let h = f.dt / sub as f32;
            for k in 0..sub {
                hang.fall(sim, f, h, 1.0 / (sub - k) as f32, self.time);
                for _ in 0..4 {
                    hang.tie_rows(&mut sim.p);
                    hang.tie_cols(&mut sim.p);
                    hang.collide(&mut sim.p, f, &body, &reach);
                }
            }
            hang.write(&sim.p, &mut self.global);
        }
    }
    /// Rumpf, Beine und Oberarme, an denen der Stoff anliegt
    fn capsules(&self, f: &Frame) -> Vec<Capsule> {
        let (g, u) = (&self.global, f.u);
        let [hi, _, ci, ni, _] = f.rig.spine;
        let mut caps = vec![(g[hi].1 - g[hi].0 * Vec3::Y * 0.04 * u, g[ci].1, 0.165 * u), (g[ci].1, g[ni].1, 0.17 * u)];
        for l in &f.rig.leg {
            caps.push((g[l.a].1, g[l.b].1, 0.105 * u));
            caps.push((g[l.b].1, g[l.c].1, 0.075 * u));
        }
        caps.extend(f.rig.arm.iter().map(|l| (g[l.a].1, g[l.b].1, 0.075 * u)));
        caps
    }
}
