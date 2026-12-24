//! Karte aller Gewässer einer Szene: Wie hoch steht das Wasser an einer Stelle, wohin fließt es?
use super::{WaterDesc, course::Run};
use glam::{Vec2, Vec3};

/// Alle Gewässer einer Szene mit der Karte ihres Wasserstands
#[derive(Default, Debug)]
pub struct WaterSet {
    pub list: Vec<WaterDesc>,
    pub n: usize,
    pub corner: Vec2,
    pub step: f32,
    /// Höhe des Spiegels und Strömung, y = −10000 heißt trocken
    pub map: Vec<Vec3>,
    /// Nummer des Gewässers in `list` je Zelle
    pub who: Vec<u8>,
}
pub const DRY: f32 = -1e4;
/// Zellen je Kante
const N: usize = 1024;

impl WaterSet {
    pub fn new(list: &[WaterDesc]) -> Self {
        let list: Vec<_> = list.iter().map(WaterDesc::whole).collect();
        let runs: Vec<_> = list.iter().map(|w| w.run()).collect();
        let (lo, hi) = bounds(&list, &runs);
        if list.is_empty() || lo.x > hi.x {
            return Self::default();
        }
        // Ein Meer ist größer als jede Karte: Rand der Karte zählt dann weiter
        let size = ((hi - lo).max_element() + 12.0).min(1200.0);
        let mut map = Map {
            corner: (lo + hi) * 0.5 - size * 0.5,
            step: size / N as f32,
            level: vec![Vec3::new(0.0, DRY, 0.0); N * N],
            near: vec![f32::MAX; N * N],
            who: vec![0; N * N],
            now: 0,
        };
        for (k, (w, r)) in list.iter().zip(&runs).enumerate() {
            map.now = k.min(255) as u8;
            if r.is_empty() {
                map.lake(w);
            }
            for q in r.iter().filter(|q| q.steep < 0.6) {
                map.stretch(q, w.flow);
            }
        }
        Self { list, n: N, corner: map.corner, step: map.step, map: map.level, who: map.who }
    }
    /// Wasserspiegel (y) und Strömung (x, z) an einer Stelle, wie die Szene sie beschreibt
    pub fn at(&self, x: f32, z: f32) -> Option<Vec3> {
        self.cell(Vec2::new(x, z)).map(|k| self.map[k])
    }
    /// Dasselbe, aber nur wenn dort ein Fluss liegt. Dazu seine Nummer
    pub fn river(&self, p: Vec2) -> Option<(usize, Vec3)> {
        let k = self.cell(p)?;
        let who = self.who[k] as usize;
        (!self.list[who].path.is_empty()).then(|| (who, self.map[k]))
    }
    /// Nummer des Gewässers an einer Stelle, 0 wenn dort keines ist
    pub fn who_at(&self, p: Vec3) -> usize {
        self.cell(Vec2::new(p.x, p.z)).map_or(0, |k| self.who[k] as usize)
    }
    /// Liegt diese Stelle auf der Karte?
    pub fn spans(&self, p: Vec2) -> bool {
        self.index(p).is_some()
    }
    fn cell(&self, p: Vec2) -> Option<usize> {
        self.index(p).filter(|k| self.map[*k].y > DRY)
    }
    fn index(&self, p: Vec2) -> Option<usize> {
        if self.map.is_empty() {
            return None;
        }
        let u = (p - self.corner) / self.step;
        if u.x < 0.0 || u.y < 0.0 || u.x >= self.n as f32 || u.y >= self.n as f32 {
            return None;
        }
        Some(u.y as usize * self.n + u.x as usize)
    }
}

impl WaterDesc {
    /// Rechteck, in dem dieses Gewässer steht oder fließt, mit seinem Ufer
    pub fn bed(&self) -> (Vec2, Vec2) {
        let (lo, hi) = bounds(std::slice::from_ref(self), &[self.run()]);
        (lo - 3.0, hi + 3.0)
    }
}
/// Mitte und halbe Kanten eines Sees
fn lake(w: &WaterDesc) -> (Vec2, Vec2) {
    (Vec2::new(w.pos.x, w.pos.z), Vec2::from(w.size) * 0.5)
}

/// Rechteck um alle Gewässer
fn bounds(list: &[WaterDesc], runs: &[Vec<Run>]) -> (Vec2, Vec2) {
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
    for (w, r) in list.iter().zip(runs) {
        for q in r {
            let c = Vec2::new(q.p.x, q.p.z);
            (lo, hi) = (lo.min(c - q.w), hi.max(c + q.w));
        }
        if r.is_empty() {
            let (c, s) = lake(w);
            (lo, hi) = (lo.min(c - s), hi.max(c + s));
        }
    }
    (lo, hi)
}

/// Die Karte im Entstehen. In jeder Zelle gewinnt das nächste Gewässer.
struct Map {
    corner: Vec2,
    step: f32,
    level: Vec<Vec3>,
    near: Vec<f32>,
    who: Vec<u8>,
    /// Nummer des Gewässers, das gerade eingetragen wird
    now: u8,
}
impl Map {
    fn lake(&mut self, w: &WaterDesc) {
        let (c, s) = lake(w);
        self.put(c, s + 3.0, |p| {
            let mut d = ((p - c).abs() - s).max_element().max(0.0);
            if let Some(shore) = &w.shore {
                d = d.max(shore.at(p) * 3.0 / shore.margin());
            }
            (d < 3.0).then_some((d, Vec3::new(0.0, w.pos.y, 0.0)))
        });
    }
    fn stretch(&mut self, q: &Run, flow: f32) {
        let c = Vec2::new(q.p.x, q.p.z);
        self.put(c, Vec2::splat(q.w * 0.5 + 3.0), |p| {
            let d = p.distance(c);
            (d < q.w * 0.5 + 3.0).then_some((d, Vec3::new(q.dir.x * flow, q.p.y, q.dir.y * flow)))
        });
    }
    /// `f` liefert für einen Ort Abstand und Wert oder nichts.
    fn put(&mut self, c: Vec2, half: Vec2, f: impl Fn(Vec2) -> Option<(f32, Vec3)>) {
        let a = ((c - half - self.corner) / self.step).max(Vec2::ZERO);
        let b = ((c + half - self.corner) / self.step).min(Vec2::splat(N as f32 - 1.0));
        for j in a.y as usize..=b.y.max(0.0) as usize {
            for i in a.x as usize..=b.x.max(0.0) as usize {
                if let Some((d, v)) = f(self.corner + (Vec2::new(i as f32, j as f32) + 0.5) * self.step)
                    && d < self.near[j * N + i]
                {
                    self.near[j * N + i] = d;
                    self.level[j * N + i] = v;
                    self.who[j * N + i] = self.now;
                }
            }
        }
    }
}
