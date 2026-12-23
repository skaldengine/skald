//! Der Lauf eines Flusses: geglättete Punkte, das Band seiner Oberfläche und seine Wasserfälle.
use super::WaterDesc;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};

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

/// Punkt auf dem geglätteten Lauf
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    pub p: Vec3,
    pub w: f32,
    /// Richtung in der Ebene
    pub dir: Vec2,
    pub steep: f32,
    along: f32,
    drop: f32,
    turb: f32,
    speed: f32,
}
pub const COLS: usize = 61;

impl WaterDesc {
    /// Punkte alle zwanzig Zentimeter, mit Richtung, Gefälle und Tempo. Leer bei einem See
    pub(super) fn run(&self) -> Vec<Run> {
        let line = smooth(&self.path);
        let (mut along, mut drop, mut turb) = (self.begin, 0.0f32, 0.0f32);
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
    /// Wie weit das Muster an jedem Punkt von `path` gewandert ist, für `begin` eines Stücks davon
    pub fn clock(&self) -> Vec<f32> {
        let run = self.run();
        let mut at = 0;
        let mut out: Vec<f32> = vec![];
        for p in self.path.windows(2) {
            out.extend(run.get(at).map(|r| r.along));
            at += steps(Vec4::from(p[0]), Vec4::from(p[1]));
        }
        out.extend(run.last().map(|r| r.along));
        out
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
}

/// Punkte des Laufs zwischen zwei Punkten der Szene
fn steps(a: Vec4, b: Vec4) -> usize {
    (a.truncate().distance(b.truncate()) / 0.2).ceil().max(1.0) as usize
}
/// Weiche Linie durch die Punkte [x, y, z, breite]
fn smooth(path: &[[f32; 4]]) -> Vec<Vec4> {
    let p: Vec<Vec4> = path.iter().map(|p| Vec4::from(*p)).collect();
    if p.len() < 2 {
        return vec![];
    }
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut line: Vec<Vec4> = vec![];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = steps(b, c);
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
    line
}
