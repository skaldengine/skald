//! Wasser: Beschreibung in der Szene, Netz des Flusses, Karte des Wasserstands und Anfangswerte der Wellen.
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};
use serde::{Deserialize, Serialize};

/// Ein Gewässer: Fluss mit `path` oder See mit `size`. Das Ufer entsteht von selbst, wo der Boden durch den Spiegel stößt.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WaterDesc {
    pub name: String,
    /// Fluss: Punkte [x, y, z, breite] auf der Oberfläche, in Fließrichtung. Steile Strecken werden zum Wasserfall
    pub path: Vec<[f32; 4]>,
    /// See: Mitte des Spiegels
    pub pos: Vec3,
    /// See: Kanten in x und z
    pub size: [f32; 2],
    /// Fließgeschwindigkeit in m/s, in steilen Strecken von selbst schneller
    pub flow: f32,
    /// Wellen: 0 = Spiegel, 0.4 = Teich, 1 = Wind auf dem See, 2 = Sturm
    pub waves: f32,
    /// Sichttiefe in Metern
    pub clear: f32,
    /// Farbe des tiefen Wassers
    pub color: [f32; 3],
    pub foam: f32,
}
impl Default for WaterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            path: vec![],
            pos: Vec3::ZERO,
            size: [0.0; 2],
            flow: 1.0,
            waves: 0.4,
            clear: 4.0,
            color: [0.035, 0.12, 0.10],
            foam: 1.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WVert {
    pub pos: [f32; 3],
    pub steep: f32,
    pub flow: [f32; 2],
    pub uv: [f32; 2],
    /// 1 = Rand des Wassers. Die Hülle eines Falls reicht darüber hinaus, damit er weich auslaufen kann
    pub edge: f32,
    /// Seit der Kante gefallene Meter
    pub drop: f32,
    /// Unruhe hinter einem Fall, 1 am Aufschlag
    pub turb: f32,
    /// Halbe Breite des Wassers
    pub half: f32,
}
/// Ein Wasserfall: Kante, Aufschlag, Geschwindigkeit unten
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Fall {
    pub top: [f32; 3],
    pub width: f32,
    pub base: [f32; 3],
    pub speed: f32,
    pub dir: [f32; 2],
    pub pad: [f32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WaterGpu {
    pub verts: u64,
    pub cols: u32,
    pub rows: u32,
    pub pos: [f32; 3],
    pub waves: f32,
    pub size: [f32; 2],
    pub clear: f32,
    pub foam: f32,
    pub color: [f32; 3],
    pub murk: f32,
    pub absorb: [f32; 3],
    pub speed: f32,
}

/// Punkt auf dem geglätteten Lauf
#[derive(Clone, Copy, Debug)]
struct Run {
    p: Vec3,
    w: f32,
    /// Richtung in der Ebene
    dir: Vec2,
    steep: f32,
    along: f32,
    drop: f32,
    turb: f32,
    speed: f32,
}
pub const COLS: usize = 61;
/// Raster des Sees unter der Kamera
pub const GRID: u32 = 200;

impl WaterDesc {
    fn run(&self) -> Vec<Run> {
        let p: Vec<Vec4> = self.path.iter().map(|p| Vec4::from(*p)).collect();
        if p.len() < 2 {
            return vec![];
        }
        let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
        let mut line: Vec<Vec4> = vec![];
        for i in 0..p.len() as isize - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let n = (b.truncate().distance(c.truncate()) / 0.2).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let q = 0.5
                    * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                // Höhe und Breite ohne Überschwingen (monotone Kurve): Wasser fließt nicht bergauf und stockt nicht im Fall
                let slope = |a: f32, b: f32| if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) };
                let mono = |a: f32, b: f32, c: f32, d: f32| {
                    let (m, n, h) = (slope(b - a, c - b), slope(c - b, d - c), t * t * (3.0 - 2.0 * t));
                    b + (c - b) * h + m * t * (1.0 - t) * (1.0 - t) - n * t * t * (1.0 - t)
                };
                line.push(Vec4::new(q.x, mono(a.y, b.y, c.y, d.y), q.z, mono(a.w, b.w, c.w, d.w)));
            }
        }
        line.push(p[p.len() - 1]);
        let (mut along, mut drop, mut turb) = (0.0, 0.0f32, 0.0f32);
        let mut dir = Vec2::X;
        let flow = self.flow.max(0.05);
        (0..line.len())
            .map(|i| {
                let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
                let d = b.truncate() - a.truncate();
                let flat = Vec2::new(d.x, d.z);
                if flat.length() > 0.02 {
                    dir = flat.normalize();
                }
                let steep = (-d.y / d.length().max(1e-4)).clamp(0.0, 1.0);
                let step = if i > 0 { line[i].truncate().distance(line[i - 1].truncate()) } else { 0.0 };
                if steep > 0.55 {
                    drop += step * steep;
                    turb = (drop / 3.0).min(1.0);
                } else {
                    drop = 0.0;
                    turb *= (-step / 3.5).exp();
                }
                // Freier Fall, von der Luft gebremst
                let speed = (flow * (1.0 + steep * 3.5)).max((flow * flow + 14.0 * drop).sqrt().min(11.0));
                // Laufzeit statt Länge: Muster, die gleichmäßig durch diese Koordinate wandern, fließen überall
                // so schnell wie das Wasser und verzerren sich nie
                along += step / speed * flow * 4.5;
                Run { p: line[i].truncate(), w: line[i].w, dir, steep, along, drop, turb, speed }
            })
            .collect()
    }
    /// Band des Flusses, zeilenweise `COLS` Ecken
    pub fn band(&self) -> Vec<WVert> {
        self.run()
            .iter()
            .flat_map(|r| {
                (0..COLS).map(move |c| {
                    let e = c as f32 / (COLS - 1) as f32 * 2.0 - 1.0;
                    // Fallendes Wasser ist ein Volumen: Das Netz ist seine Hülle, vorn und seitlich etwas größer
                    let hull = (r.drop / 2.5).min(1.0) * r.steep;
                    let wide = e * (1.0 + hull * 0.4);
                    let side = Vec2::new(-r.dir.y, r.dir.x) * wide * r.w * 0.5;
                    let out = r.dir * (r.steep * (1.0 - e * e) * 0.3 + hull * 0.5);
                    let mid = if r.drop > 0.0 { 1.0 } else { 1.0 - e.abs().powi(3) };
                    WVert {
                        pos: [r.p.x + side.x + out.x, r.p.y, r.p.z + side.y + out.y],
                        steep: r.steep,
                        flow: (r.dir * r.speed * mid).into(),
                        uv: [wide * r.w * 0.5, r.along],
                        edge: wide,
                        drop: r.drop,
                        turb: if r.drop > 0.0 { 0.0 } else { r.turb },
                        half: r.w * 0.5,
                    }
                })
            })
            .collect()
    }
    /// Wasserfälle in diesem Fluss, ab anderthalb Metern Höhe
    pub fn falls(&self) -> Vec<Fall> {
        let run = self.run();
        run.chunk_by(|a, b| (a.drop > 0.0) == (b.drop > 0.0))
            .filter(|c| c[0].drop > 0.0 && c[c.len() - 1].drop > 1.5)
            .map(|c| {
                let (a, b) = (&c[0], &c[c.len() - 1]);
                Fall { top: a.p.into(), width: b.w, base: b.p.into(), speed: b.speed, dir: b.dir.into(), pad: [0.0; 2] }
            })
            .collect()
    }
    pub fn gpu(&self, verts: u64, count: usize) -> WaterGpu {
        // Rot verschwindet zuerst, Blaugrün reicht am weitesten
        let k = 1.6 / self.clear.max(0.05);
        let river = verts != 0;
        WaterGpu {
            verts,
            cols: if river { COLS as u32 } else { GRID },
            rows: if river { (count / COLS) as u32 } else { GRID },
            pos: self.pos.into(),
            waves: self.waves,
            size: self.size,
            clear: self.clear,
            foam: self.foam,
            color: self.color,
            murk: 0.9 / self.clear.max(0.05),
            absorb: [k * 1.0, k * 0.34, k * 0.38],
            speed: self.flow,
        }
    }
}

/// Alle Gewässer einer Szene mit der Karte ihres Wasserstands
#[derive(Default, Debug)]
pub struct WaterSet {
    pub list: Vec<WaterDesc>,
    pub n: usize,
    pub corner: Vec2,
    pub step: f32,
    /// Höhe des Spiegels und Strömung, y = −10000 heißt trocken
    pub map: Vec<Vec3>,
}
pub const DRY: f32 = -1e4;
impl WaterSet {
    pub fn new(list: &[WaterDesc]) -> Self {
        let runs: Vec<_> = list.iter().map(|w| w.run()).collect();
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for (w, r) in list.iter().zip(&runs) {
            for q in r {
                let c = Vec2::new(q.p.x, q.p.z);
                (lo, hi) = (lo.min(c - q.w), hi.max(c + q.w));
            }
            if r.is_empty() {
                let (c, s) = (Vec2::new(w.pos.x, w.pos.z), Vec2::from(w.size) * 0.5);
                (lo, hi) = (lo.min(c - s), hi.max(c + s));
            }
        }
        if list.is_empty() || lo.x > hi.x {
            return Self::default();
        }
        let n = 1024;
        // Ein Meer ist größer als jede Karte: Rand der Karte zählt dann weiter
        let size = ((hi - lo).max_element() + 12.0).min(1200.0);
        let corner = (lo + hi) * 0.5 - size * 0.5;
        let step = size / n as f32;
        let mut map = vec![Vec3::new(0.0, DRY, 0.0); n * n];
        let mut near = vec![f32::MAX; n * n];
        for (w, r) in list.iter().zip(&runs) {
            let mut put = |c: Vec2, half: Vec2, f: &dyn Fn(Vec2) -> Option<(f32, Vec3)>| {
                let a = ((c - half - corner) / step).max(Vec2::ZERO);
                let b = ((c + half - corner) / step).min(Vec2::splat(n as f32 - 1.0));
                for j in a.y as usize..=b.y.max(0.0) as usize {
                    for i in a.x as usize..=b.x.max(0.0) as usize {
                        if let Some((d, v)) = f(corner + (Vec2::new(i as f32, j as f32) + 0.5) * step)
                            && d < near[j * n + i]
                        {
                            near[j * n + i] = d;
                            map[j * n + i] = v;
                        }
                    }
                }
            };
            if r.is_empty() {
                let (c, s) = (Vec2::new(w.pos.x, w.pos.z), Vec2::from(w.size) * 0.5);
                put(c, s + 3.0, &|p| {
                    let d = ((p - c).abs() - s).max_element().max(0.0);
                    (d < 3.0).then_some((d, Vec3::new(0.0, w.pos.y, 0.0)))
                });
            }
            for q in r.iter().filter(|q| q.steep < 0.6) {
                let c = Vec2::new(q.p.x, q.p.z);
                put(c, Vec2::splat(q.w * 0.5 + 3.0), &|p| {
                    let d = p.distance(c);
                    (d < q.w * 0.5 + 3.0).then_some((d, Vec3::new(q.dir.x * w.flow, q.p.y, q.dir.y * w.flow)))
                });
            }
        }
        Self { list: list.to_vec(), n, corner, step, map }
    }
    /// Wasserspiegel (y) und Strömung (x, z) an einer Stelle
    pub fn at(&self, x: f32, z: f32) -> Option<Vec3> {
        if self.map.is_empty() {
            return None;
        }
        let u = (Vec2::new(x, z) - self.corner) / self.step;
        if u.x < 0.0 || u.y < 0.0 || u.x >= self.n as f32 || u.y >= self.n as f32 {
            return None;
        }
        Some(self.map[u.y as usize * self.n + u.x as usize]).filter(|v| v.y > DRY)
    }
}

pub const WAVE_N: usize = 256;
pub const PATCH: [f32; 3] = [61.0, 17.3, 4.7];
/// Anfangswerte der drei Wellenfelder. Jedes deckt ein eigenes Band von Wellenlängen ab und hat im Mittel die Steigung 1.
pub fn spectrum() -> Vec<Vec<[f32; 2]>> {
    let wind = Vec2::new(0.93, 0.37).normalize();
    (0..3)
        .map(|c| {
            let l = PATCH[c];
            let k0 = std::f32::consts::TAU / l;
            let lo = if c == 0 { 0.0 } else { std::f32::consts::TAU / PATCH[c] * 5.0 };
            let hi = if c == 2 { k0 * 100.0 } else { std::f32::consts::TAU / PATCH[c + 1] * 5.0 };
            let mut x = 0x9e37_79b9u32.wrapping_mul(c as u32 * 7 + 3) | 1;
            let mut rnd = || {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 8) as f32 / 16_777_216.0
            };
            let mut out = vec![[0.0f32; 2]; WAVE_N * WAVE_N];
            let mut sum = 0.0;
            for j in 0..WAVE_N {
                for i in 0..WAVE_N {
                    let f = |v: usize| if v < WAVE_N / 2 { v as f32 } else { v as f32 - WAVE_N as f32 };
                    let k = Vec2::new(f(i), f(j)) * k0;
                    let len = k.length();
                    let (a, b) = (rnd().max(1e-6), rnd());
                    if len < lo.max(k0 * 0.5) || len >= hi {
                        continue;
                    }
                    let cos = k.dot(wind) / len;
                    // Ruhige Gewässer: Wellen kommen aus allen Richtungen, nur bevorzugt mit dem Wind
                    let p = (len.powi(-4)
                        * (-(1.0 / (len * 6.0)).powi(2)).exp()
                        * (0.25 + 0.75 * cos * cos)
                        * if cos < 0.0 { 0.35 } else { 1.0 })
                    .sqrt();
                    let r = (-2.0 * a.ln()).sqrt() * p;
                    let w = b * std::f32::consts::TAU;
                    out[j * WAVE_N + i] = [r * w.cos(), r * w.sin()];
                    sum += (r * len).powi(2) * 2.0;
                }
            }
            let g = 1.0 / sum.sqrt().max(1e-9);
            out.iter_mut().for_each(|v| *v = [v[0] * g, v[1] * g]);
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rivers_fall_and_have_a_level() {
        let w = WaterDesc {
            path: vec![[0.0, 8.0, -20.0, 4.0], [0.0, 8.0, -10.0, 4.0], [0.0, 0.0, -9.0, 4.0], [0.0, 0.0, 10.0, 6.0]],
            flow: 2.0,
            ..Default::default()
        };
        let b = w.band();
        assert_eq!(b.len() % COLS, 0);
        assert!(b.iter().any(|v| v.steep > 0.9) && b.windows(COLS + 1).all(|v| v[COLS].pos[1] <= v[0].pos[1] + 1e-4));
        let s =
            WaterSet::new(&[w, WaterDesc { pos: Vec3::new(30.0, 2.0, 0.0), size: [10.0, 10.0], ..Default::default() }]);
        assert!((s.at(0.0, -15.0).unwrap().y - 8.0).abs() < 0.05);
        let v = s.at(1.0, 5.0).unwrap();
        assert!(v.y.abs() < 0.05 && v.z > 1.5);
        assert_eq!(s.at(30.0, 3.0).unwrap().y, 2.0);
        assert!(s.at(18.0, 0.0).is_none());
    }
}
