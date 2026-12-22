//! Funken, Schneestaub, Atem, Splitter. Beschrieben als Tabelle, simuliert auf dem Prozessor.
use crate::scene::Rng;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::{Particle, RibbonVert};

/// Ein Stoß Partikel oder, mit `rate`, eine dauerhafte Quelle.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FxDesc {
    /// "staub", "glut", "brocken", "funke", "flamme", "gischt"
    pub kind: String,
    pub pos: Vec3,
    pub count: u32,
    /// Teilchen je Sekunde (nur bei fx.emitter)
    pub rate: f32,
    /// Halbe Kanten des Startbereichs
    pub area: Vec3,
    pub vel: Vec3,
    /// Zufällige Geschwindigkeit in alle Richtungen
    pub spread: f32,
    pub size: f32,
    /// Größe am Ende im Verhältnis zum Anfang
    pub grow: f32,
    pub life: f32,
    pub gravity: f32,
    pub drag: f32,
    pub color: [f32; 4],
    /// Wie stark der Wind mitnimmt
    pub wind: f32,
}
impl Default for FxDesc {
    fn default() -> Self {
        Self {
            kind: "staub".into(),
            pos: Vec3::ZERO,
            count: 10,
            rate: 0.0,
            area: Vec3::ZERO,
            vel: Vec3::Y,
            spread: 0.5,
            size: 0.05,
            grow: 1.0,
            life: 1.0,
            gravity: 0.0,
            drag: 1.0,
            color: [1.0; 4],
            wind: 0.0,
        }
    }
}
#[derive(Clone)]
struct P {
    pos: Vec3,
    vel: Vec3,
    t: f32,
    life: f32,
    size: f32,
    grow: f32,
    gravity: f32,
    drag: f32,
    wind: f32,
    color: [f32; 4],
    kind: u8,
}
pub struct Emitter {
    pub id: u32,
    pub desc: FxDesc,
    /// Entity, der die Quelle folgt
    pub follow: Option<u32>,
    acc: f32,
}
/// Leuchtende Spur hinter einer Klinge
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct TrailDesc {
    pub color: [f32; 4],
    pub life: f32,
    /// Ab welchem Teil der Klinge, 0 = am Heft
    pub from: f32,
}
impl Default for TrailDesc {
    fn default() -> Self {
        Self { color: [1.0; 4], life: 0.25, from: 0.3 }
    }
}
/// Blitz zwischen zwei Punkten
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct BoltDesc {
    pub from: Vec3,
    pub to: Vec3,
    pub color: [f32; 4],
    pub width: f32,
    pub life: f32,
    /// Wie weit er in Metern ausschlägt
    pub jag: f32,
    /// Wie stark er seine Umgebung beleuchtet, 0 = gar nicht
    pub light: f32,
}
impl Default for BoltDesc {
    fn default() -> Self {
        Self {
            from: Vec3::ZERO,
            to: Vec3::Y,
            color: [6.0, 9.0, 14.0, 1.0],
            width: 0.06,
            life: 0.25,
            jag: 0.6,
            light: 1.0,
        }
    }
}
/// Leuchtender Ring am Boden. `from == to` ergibt einen Warnkreis, der sich in `life` Sekunden füllt
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RingDesc {
    pub pos: Vec3,
    pub from: f32,
    pub to: f32,
    pub width: f32,
    pub life: f32,
    pub color: [f32; 4],
}
impl Default for RingDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, from: 0.5, to: 8.0, width: 0.8, life: 0.5, color: [1.0; 4] }
    }
}
struct Trail {
    id: u32,
    who: u32,
    d: TrailDesc,
    /// Heft und Spitze mit Alter und Tempo der Spitze, das neueste zuletzt
    at: Vec<(Vec3, Vec3, f32, f32)>,
    on: bool,
    /// Zurückgelegter Weg, damit das Muster an der Luft haftet
    way: f32,
}
/// Farbe auf 1 gebracht, dazu ihre Stärke
fn hue(c: [f32; 4]) -> ([f32; 3], f32) {
    let m = c[0].max(c[1]).max(c[2]).max(1e-4);
    ([c[0] / m, c[1] / m, c[2] / m], m.min(12.0) * c[3])
}

pub struct Fx {
    p: Vec<P>,
    trails: Vec<Trail>,
    bolts: Vec<(BoltDesc, f32, u64)>,
    rings: Vec<(RingDesc, f32)>,
    pub emitters: Vec<Emitter>,
    rng: Rng,
}
impl Default for Fx {
    fn default() -> Self {
        Self { p: vec![], trails: vec![], bolts: vec![], rings: vec![], emitters: vec![], rng: Rng(99) }
    }
}
pub const KINDS: [&str; 6] = ["staub", "glut", "brocken", "funke", "flamme", "gischt"];
const MAX: usize = 6000;

impl Fx {
    pub fn burst(&mut self, d: &FxDesc, n: u32) {
        let kind = KINDS.iter().position(|k| *k == d.kind).unwrap_or(0) as u8;
        for _ in 0..n {
            if self.p.len() >= MAX {
                return;
            }
            let r = &mut self.rng;
            let mut b = || Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            let (o, mut s) = (b(), b());
            while s.length_squared() > 1.0 {
                s = b();
            }
            let (l, z) = (r.range(0.6, 1.3), r.range(0.55, 1.4));
            self.p.push(P {
                pos: d.pos + o * d.area,
                vel: d.vel * r.range(0.7, 1.2) + s * d.spread,
                t: 0.0,
                life: d.life * l,
                size: d.size * z,
                grow: d.grow,
                gravity: d.gravity,
                drag: d.drag,
                wind: d.wind,
                color: d.color,
                kind,
            });
        }
    }
    pub fn emitter(&mut self, id: u32, desc: FxDesc, follow: Option<u32>) {
        self.emitters.push(Emitter { id, desc, follow, acc: 0.0 });
    }
    pub fn stop(&mut self, id: u32) {
        self.emitters.retain(|e| e.id != id);
        for t in self.trails.iter_mut().filter(|t| t.id == id) {
            t.on = false;
        }
    }
    pub fn trail(&mut self, id: u32, who: u32, d: TrailDesc) {
        self.trails.push(Trail { id, who, d, at: vec![], on: true, way: 0.0 });
    }
    pub fn bolt(&mut self, d: BoltDesc) {
        let seed = (self.rng.range(0.0, 1.0) * 1e9) as u64;
        self.bolts.push((d, 0.0, seed));
    }
    pub fn ring(&mut self, d: RingDesc) {
        self.rings.push((d, 0.0));
    }
    /// Laufende Spuren und wem sie folgen
    pub fn trails(&self) -> Vec<(u32, u32)> {
        self.trails.iter().filter(|t| t.on).map(|t| (t.id, t.who)).collect()
    }
    /// Neue Lage der Klinge eintragen. Ohne Klinge endet die Spur
    pub fn sweep(&mut self, id: u32, blade: Option<(Vec3, Vec3)>) {
        let Some(t) = self.trails.iter_mut().find(|t| t.id == id) else { return };
        match blade {
            Some((a, b)) => t.at.push((a.lerp(b, t.d.from), b, 0.0, 0.0)),
            None => t.on = false,
        }
    }
    /// Lichter der Effekte: Ort, Farbe, Stärke, Reichweite
    pub fn lights(&self) -> Vec<(Vec3, [f32; 3], f32, f32)> {
        let mut v = vec![];
        for (d, t, _) in &self.bolts {
            let ((c, p), k) = (hue(d.color), (1.0 - t / d.life).max(0.0) * d.light);
            if k <= 0.0 {
                continue;
            }
            v.push((d.to + Vec3::Y * 0.6, c, p * 9.0 * k, 26.0));
            v.push((d.from.lerp(d.to, 0.6), c, p * 5.0 * k, 26.0));
        }
        for (d, t) in self.rings.iter().filter(|r| r.0.from != r.0.to) {
            let (c, p) = hue(d.color);
            v.push((d.pos + Vec3::Y * 0.8, c, p * 4.0 * (1.0 - t / d.life).max(0.0).powi(2), d.to + 8.0));
        }
        for t in &self.trails {
            if let Some(&(a, b, _, s)) = t.at.last()
                && s > 4.0
            {
                let (c, p) = hue(t.d.color);
                v.push((a.lerp(b, 0.7), c, p * 0.6 * (s / 20.0).min(1.0), 9.0));
            }
        }
        v
    }
    /// Bänder als Dreiecke: Spuren, Blitze, Ringe
    pub fn ribbons(&self, cam: Vec3, ground: &dyn Fn(f32, f32) -> f32) -> Vec<RibbonVert> {
        let mut o: Vec<RibbonVert> = vec![];
        let mut quad = |p: [Vec3; 4], uv: [[f32; 2]; 4], seed: [f32; 2], c: [[f32; 4]; 2], kind: f32| {
            for k in [0, 1, 2, 0, 2, 3] {
                let hin = usize::from(k == 1 || k == 2);
                o.push(RibbonVert { pos: p[k].into(), kind, color: c[hin], uv: uv[k], seed: seed[hin], pad: 0.0 });
            }
        };
        for t in &self.trails {
            let n = t.at.len();
            let mut way = t.way;
            for i in 0..n.saturating_sub(1) {
                let g = |j: isize| t.at[(i as isize + j).clamp(0, n as isize - 1) as usize];
                let (z, a, b, c) = (g(-1), g(0), g(1), g(2));
                let cr = |p: Vec3, q: Vec3, r: Vec3, s: Vec3, k: f32| {
                    0.5 * (2.0 * q
                        + (r - p) * k
                        + (2.0 * p - 5.0 * q + 4.0 * r - s) * k * k
                        + (3.0 * q - p - 3.0 * r + s) * k * k * k)
                };
                let step = a.1.distance(b.1);
                let m = ((step / 0.12).ceil() as usize).clamp(1, 12);
                let at = |k: f32| {
                    let age = (a.2 + (b.2 - a.2) * k) / t.d.life;
                    let s = a.3 + (b.3 - a.3) * k;
                    let mut c4 = t.d.color;
                    c4[3] *= ((s - 3.0) / 9.0).clamp(0.0, 1.0);
                    // Heiße Luft steigt: ältere Teile der Spur heben sich
                    let auf = Vec3::Y * age * age * 0.25;
                    (cr(z.0, a.0, b.0, c.0, k) + auf, cr(z.1, a.1, b.1, c.1, k) + auf, age.min(1.0), way + step * k, c4)
                };
                for j in 0..m {
                    let (p, q) = (at(j as f32 / m as f32), at((j + 1) as f32 / m as f32));
                    quad(
                        [p.0, q.0, q.1, p.1],
                        [[p.2, 0.0], [q.2, 0.0], [q.2, 1.0], [p.2, 1.0]],
                        [p.3, q.3],
                        [p.4, q.4],
                        0.0,
                    );
                }
                way += step;
            }
        }
        for (d, t, seed) in &self.bolts {
            // Alle paar hundertstel Sekunden springt der Blitz in eine neue Form
            let mut r = Rng(seed.wrapping_add((t / 0.045) as u64 * 7919) | 1);
            let k = (1.0 - t / d.life).clamp(0.0, 1.0);
            let mut line = |a: Vec3, b: Vec3, jag: f32, w: f32, hell: f32, r: &mut Rng| -> Vec<Vec3> {
                let mut p = vec![a, b];
                let mut j = jag;
                while p.len() < 48 {
                    let mut q = Vec::with_capacity(p.len() * 2);
                    for s in p.windows(2) {
                        q.push(s[0]);
                        q.push(
                            (s[0] + s[1]) * 0.5
                                + Vec3::new(r.range(-1.0, 1.0), r.range(-0.6, 0.6), r.range(-1.0, 1.0)) * j,
                        );
                    }
                    q.push(b);
                    (p, j) = (q, j * 0.52);
                }
                let c = [d.color[0], d.color[1], d.color[2], d.color[3] * hell * k * r.range(0.6, 1.0)];
                let side = |i: usize| {
                    (p[(i + 1).min(p.len() - 1)] - p[i.max(1) - 1]).cross(cam - p[i]).normalize_or(Vec3::X) * w * 5.0
                };
                for i in 0..p.len() - 1 {
                    let (s, e) = (side(i), side(i + 1));
                    let (x, y) = (i as f32 / p.len() as f32, (i + 1) as f32 / p.len() as f32);
                    quad(
                        [p[i] - s, p[i + 1] - e, p[i + 1] + e, p[i] + s],
                        [[x, -1.0], [y, -1.0], [y, 1.0], [x, 1.0]],
                        [x, y],
                        [c, c],
                        1.0,
                    );
                }
                p
            };
            let main = line(d.from, d.to, d.jag, d.width, 1.0, &mut r);
            let len = d.from.distance(d.to);
            for _ in 0..5 {
                let i = r.range(0.1, 0.8) * main.len() as f32;
                let a = main[i as usize];
                let to = a
                    + ((d.to - a).normalize_or(-Vec3::Y)
                        + Vec3::new(r.range(-1.0, 1.0), r.range(-0.5, 0.5), r.range(-1.0, 1.0)) * 0.9)
                        * len
                        * r.range(0.08, 0.26);
                line(a, to, d.jag * 0.45, d.width * 0.5, 0.45, &mut r);
            }
        }
        for (d, t) in &self.rings {
            let q = (t / d.life).clamp(0.0, 1.0);
            let on = |a: f32, r: f32, h: f32| {
                let (x, z) = (d.pos.x + a.cos() * r, d.pos.z + a.sin() * r);
                Vec3::new(x, ground(x, z).max(d.pos.y - 1.0) + 0.05 + h, z)
            };
            let mark = d.from == d.to;
            let r = if mark { d.to } else { d.from + (d.to - d.from) * (1.0 - (1.0 - q).powf(1.7)) };
            let n = ((r * 9.0) as usize).clamp(48, 160);
            let mut c = d.color;
            c[3] *= if mark { (q * 6.0).min(1.0) } else { (1.0 - q).powf(1.2) };
            for i in 0..n {
                let (a, b) =
                    (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU);
                let s = [a * r, b * r];
                if mark {
                    for k in 0..5 {
                        let (u, v) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
                        quad(
                            [on(a, r * u, 0.0), on(b, r * u, 0.0), on(b, r * v, 0.0), on(a, r * v, 0.0)],
                            [[q, u], [q, u], [q, v], [q, v]],
                            [a, b],
                            [c, c],
                            3.0,
                        );
                    }
                } else {
                    let (i, h) = ((r - d.width).max(0.0), d.width * (0.35 + 0.65 * (1.0 - q)));
                    quad(
                        [on(a, i, 0.0), on(b, i, 0.0), on(b, r, 0.0), on(a, r, 0.0)],
                        [[q, 0.0], [q, 0.0], [q, 1.0], [q, 1.0]],
                        s,
                        [c, c],
                        2.0,
                    );
                    quad(
                        [on(a, r, 0.0), on(b, r, 0.0), on(b, r + h * 0.35, h), on(a, r + h * 0.35, h)],
                        [[q, 0.0], [q, 0.0], [q, 1.0], [q, 1.0]],
                        s,
                        [c, c],
                        4.0,
                    );
                }
            }
        }
        o
    }
    pub fn step(&mut self, dt: f32, wind: Vec3, ground: &dyn Fn(f32, f32) -> f32, see: &dyn Fn(f32, f32) -> f32) {
        for t in &mut self.trails {
            if let [.., a, b] = &mut t.at[..]
                && b.2 == 0.0
            {
                b.3 = a.1.distance(b.1) / dt.max(1e-4);
            }
            for a in &mut t.at {
                a.2 += dt;
            }
            while t.at.len() > 1 && t.at[1].2 > t.d.life {
                t.way += t.at[0].1.distance(t.at[1].1);
                t.at.remove(0);
            }
        }
        self.trails.retain(|t| t.on || t.at.last().is_some_and(|a| a.2 < t.d.life));
        self.bolts.retain_mut(|b| {
            b.1 += dt;
            b.1 < b.0.life
        });
        self.rings.retain_mut(|r| {
            r.1 += dt;
            r.1 < r.0.life
        });
        let mut todo = vec![];
        for e in &mut self.emitters {
            e.acc += e.desc.rate * dt;
            let n = e.acc.floor();
            e.acc -= n;
            if n > 0.0 {
                todo.push((e.desc.clone(), n as u32));
            }
        }
        for (d, n) in todo {
            self.burst(&d, n);
        }
        for p in &mut self.p {
            p.t += dt;
            p.vel += (Vec3::Y * -p.gravity + (wind * p.wind - p.vel) * p.drag) * dt;
            p.pos += p.vel * dt;
            if p.kind == 5 && p.pos.y < see(p.pos.x, p.pos.z) {
                p.t = p.life;
            }
            if p.kind != 1 && p.kind != 4 {
                let g = ground(p.pos.x, p.pos.z);
                if p.pos.y < g + p.size * 0.3 {
                    p.pos.y = g + p.size * 0.3;
                    p.vel =
                        Vec3::new(p.vel.x * 0.5, p.vel.y.abs() * if p.kind == 0 { 0.0 } else { 0.28 }, p.vel.z * 0.5);
                }
            }
        }
        self.p.retain(|p| p.t < p.life);
    }
    pub fn count(&self) -> usize {
        self.p.len()
    }
    pub fn view(&self) -> Vec<Particle> {
        self.p
            .iter()
            .map(|p| {
                let q = p.t / p.life;
                // Weich ein- und ausblenden, Staub löst sich langsam auf
                let a = (q * 12.0).min(1.0)
                    * if p.kind == 0 || p.kind == 4 { (1.0 - q).powf(1.4) } else { (1.0 - q).min(0.35) / 0.35 };
                let c = p.color;
                Particle {
                    pos: p.pos.into(),
                    size: p.size * (1.0 + (p.grow - 1.0) * q.sqrt()),
                    color: [c[0], c[1], c[2], c[3] * a],
                    vel: p.vel.into(),
                    kind: p.kind as f32,
                }
            })
            .collect()
    }
}
