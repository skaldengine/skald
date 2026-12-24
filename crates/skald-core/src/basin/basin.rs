//! Ein Becken: Wasser, dessen Stand gerechnet wird.
use super::{
    bed::Probe,
    flow::Work,
    grid::{DRY, Grid, Surface},
    sea,
    spring::{self, Spring},
};
use crate::{assets::Height, phys::Phys};
use glam::{Vec2, Vec3};
use skald_render::{Cells, Edge, Sea, Swell, WaterDesc};
use std::sync::Mutex;

/// Mehr Teilschritte gibt es nicht, lieber läuft das Wasser einmal langsamer
const MOST_STEPS: usize = 8;
/// Nach so vielen ruhigen Bildern schläft das Becken
const CALM: u32 = 90;
/// Zeilen, die ein neues Becken je Bild abtastet, wenn es mitten im Spiel dazukommt
const PORTION: usize = 48;

pub struct Basin {
    pub g: Grid,
    /// Nur zwischen diesen Höhen liegt sein Wasser
    pub bottom: f32,
    pub top: f32,
    pub springs: Vec<Spring>,
    /// Ändert sich mit dem Grund, damit die Karte weiß, wann er neu hinauf muss
    pub bed: u32,
    edge: Edge,
    rough: f32,
    reach: f32,
    start: f32,
    fill: Vec<Vec3>,
    work: Work,
    /// Bis zu dieser Zeile ist der Grund abgetastet
    known: usize,
    calm: u32,
    /// Die Dünung füllt das Becken von Anfang an und muss nicht erst vom Rand hereinlaufen
    rolling: bool,
    /// Verdrängtes Wasser, für das im letzten Bild kein Platz war
    late: Vec<Push>,
    /// Umgebung, die gerade gerechnet wird, in Zellen
    pub near: [(usize, usize); 2],
    /// Zählt mit jeder Änderung am Wasser hoch
    pub(super) age: u64,
    /// Was zuletzt für ein Bild zusammengestellt wurde, und wofür: Alter, ob es ruhte, erste Zelle
    pub(super) shown: Mutex<Option<((u64, bool, [usize; 2]), Cells)>>,
    /// Listen davor, solange jemand sie noch hält
    pub(super) past: Mutex<Vec<std::sync::Arc<Vec<skald_render::Cell>>>>,
}
/// Eine Kraft auf das Wasser: Stoß in Newtonsekunden und verdrängte Kubikmeter
#[derive(Clone, Copy, Debug)]
pub struct Push {
    pub pos: Vec3,
    pub radius: f32,
    pub kick: Vec2,
    pub volume: f32,
}

impl Basin {
    pub fn new(d: &WaterDesc, all: &[WaterDesc]) -> Option<Self> {
        let (corner, n, cell) = d.area()?;
        let s = d.sim.as_ref()?;
        Some(Self {
            g: Grid::new(corner, n, cell),
            bottom: d.bottom.unwrap_or(d.pos.y - 40.0),
            top: d.top.unwrap_or(d.pos.y + 8.0),
            springs: spring::collect(d, all),
            bed: 0,
            edge: s.edge(),
            rough: s.rough,
            reach: s.reach,
            start: d.pos.y,
            fill: d.fill.clone(),
            work: Work::new(n[0] * n[1], n[1]),
            known: 0,
            calm: 0,
            rolling: false,
            late: vec![],
            near: [(0, n[0]), (0, n[1])],
            age: 0,
            shown: Mutex::default(),
            past: Mutex::default(),
        })
    }
    pub fn edge(&self) -> Edge {
        self.edge
    }
    pub fn is_ready(&self) -> bool {
        self.known >= self.g.nz
    }
    pub fn rests(&self) -> bool {
        self.calm >= CALM
    }
    pub fn wake(&mut self) {
        self.calm = 0;
    }
    pub fn covers(&self, p: Vec2) -> bool {
        self.g.cell_of(p).is_some()
    }
    /// Zwischen Boden und Decke dieses Wassers, mit etwas Luft nach oben
    pub fn spans(&self, y: f32) -> bool {
        (self.bottom - 0.5..=self.top + 0.5).contains(&y)
    }
    /// Grund abtasten: alles auf einmal oder ein Stück. Danach füllt sich das Becken bis zu seinem Anfangsstand.
    pub fn survey(&mut self, phys: &Phys, height: Option<&Height>, now: bool) {
        if self.is_ready() {
            return;
        }
        let to = if now { self.g.nz } else { (self.known + PORTION).min(self.g.nz) };
        Probe { phys, height, bottom: self.bottom, top: self.top }.rows(&mut self.g, self.known, to);
        self.known = to;
        if self.is_ready() {
            self.begin();
        }
    }
    fn begin(&mut self) {
        for k in 0..self.g.h.len() {
            self.g.h[k] = (self.start - self.g.bed[k]).max(0.0);
        }
        for f in std::mem::take(&mut self.fill) {
            if let Some(c) = self.g.cell_of(Vec2::new(f.x, f.z)) {
                self.g.fill_from(c, f.y);
            }
        }
        self.bed += 1;
        self.age += 1;
    }
    /// Etwas Festes hat sich in diesem Quader bewegt
    pub fn touch(&mut self, phys: &Phys, height: Option<&Height>, lo: Vec3, hi: Vec3) {
        let (a, b) = (Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z));
        let far = self.g.corner + Vec2::new(self.g.nx as f32, self.g.nz as f32) * self.g.cell;
        let apart = b.cmplt(self.g.corner).any() || a.cmpgt(far).any() || hi.y < self.bottom || lo.y > self.top;
        if !self.is_ready() || apart {
            return;
        }
        let probe = Probe { phys, height, bottom: self.bottom, top: self.top };
        if probe.patch(&mut self.g, a, b) {
            self.bed += 1;
            self.age += 1;
            self.wake();
        }
    }
    /// Ein Bild weiter. `level`: Stand des offenen Wassers draußen
    pub fn step(&mut self, dt: f32, level: f32, swell: Option<&Swell>, waves: Option<&Sea>, eye: Vec2) {
        if !self.is_ready() || dt <= 0.0 {
            return;
        }
        let rolls = swell.is_some() || waves.is_some();
        if rolls || self.springs.iter().any(|s| s.rate != 0.0) {
            self.wake();
        }
        if self.edge == Edge::Sea && (level - self.start).abs() > 1e-4 {
            self.start = level;
            self.wake();
        }
        if self.rests() {
            return;
        }
        self.age += 1;
        if rolls && self.edge == Edge::Sea && !self.rolling {
            self.rolling = true;
            sea::roll(&mut self.g, swell, waves, level);
        }
        let (mid, r) = ((eye - self.g.corner) / self.g.cell, self.reach / self.g.cell);
        let span = |m: f32, n: usize| ((m - r).clamp(0.0, n as f32) as usize, (m + r).clamp(0.0, n as f32) as usize);
        self.near = [span(mid.x, self.g.nx), span(mid.y, self.g.nz)];
        std::mem::take(&mut self.late).iter().for_each(|p| self.push(p));
        let [x, z] = self.near;
        if x.1 < x.0 + 4 || z.1 < z.0 + 4 {
            return;
        }
        let (mut deep, mut fast) = self.work.scan(&self.g, x, z);
        deep = deep.max(level - self.start);
        fast = fast.max(self.springs.iter().fold(0.0, |m, s| m.max(s.vel.length())));
        let limit = 0.45 * self.g.cell / ((9.81 * deep.max(0.05)).sqrt() + fast);
        let n = ((dt / limit).ceil() as usize).clamp(1, MOST_STEPS);
        let part = (dt / n as f32).min(limit * 1.5);
        for k in 0..n {
            if k > 0 {
                self.work.scan(&self.g, x, z);
            }
            self.springs.iter().for_each(|s| s.pour(&mut self.g, part));
            if self.edge == Edge::Sea {
                sea::meet(&mut self.g, (swell, waves), level, part, x, z);
            }
            self.work.step(&mut self.g, part, self.rough);
            if self.edge == Edge::Open {
                sea::leave(&mut self.g);
            }
        }
        self.calm = if fast < 0.012 { self.calm + 1 } else { 0 };
        if self.rests() {
            self.g.u.iter_mut().chain(&mut self.g.w).chain(&mut self.g.qx).chain(&mut self.g.qz).for_each(|v| *v = 0.0);
        }
    }
    pub fn surface(&self, p: Vec2) -> Option<Surface> {
        self.is_ready().then(|| self.g.surface(p)).flatten()
    }
    /// Stoß auf die Zellen im Umkreis verteilen
    pub fn push(&mut self, p: &Push) {
        let at = Vec2::new(p.pos.x, p.pos.z);
        if !self.is_ready() || !self.covers(at) {
            return;
        }
        let g = &mut self.g;
        let r = p.radius.max(g.cell * 0.75);
        let mut list = vec![];
        let mut sum = 0.0;
        for (i, j) in g.cells(at - r, at + r) {
            let k = j * g.nx + i;
            let d = g.at(i, j).distance_squared(at) / (r * r);
            if d < 1.0 && g.h[k] > DRY * 4.0 && i > 0 && j > 0 {
                let w = (1.0 - d) * (1.0 - d);
                sum += w;
                list.push((k, w));
            }
        }
        if sum <= 0.0 {
            return;
        }
        self.age += 1;
        let area = g.cell * g.cell;
        let limit = 0.5 * g.cell / 0.0167;
        let mut left = p.volume;
        for (k, w) in list {
            let w = w / sum;
            let dv = (p.kick * w / (1000.0 * g.h[k].max(0.1) * area)).clamp_length_max(limit.min(4.0));
            // Je zur Hälfte auf die beiden Kanten der Zelle
            g.u[k] += dv.x * 0.5;
            g.u[k - 1] += dv.x * 0.5;
            g.w[k] += dv.y * 0.5;
            g.w[k - g.nx] += dv.y * 0.5;
            let dh = (p.volume * w / area).clamp(-g.h[k] * 0.5, 0.25);
            g.h[k] += dh;
            left -= dh * area;
        }
        if left.abs() > 1e-5 {
            self.late.push(Push { kick: Vec2::ZERO, volume: left, ..*p });
        }
        if p.kick.length() > 0.5 || p.volume.abs() > 1e-4 {
            self.wake();
        }
    }
}
