//! Das offene Meer auf der Karte: zwei Wellenfelder aus der Liste des Spiels, Schaum auf den Kämmen, Kielwasser. Die
//! Arbeit ist in jedem Bild gleich groß, wie weit man auch sieht. Entsteht erst mit dem ersten Meer.
use super::{
    super::{Ctx, kept::Kept, mips::mips, pipes::F16},
    waves::Waves,
};
use crate::{
    View,
    water::{Bin, SEA_EDGE, SeaView, Trail},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};

/// Stellen je Kante eines Felds, so viele wie bei den kleinen Wellen: Beide teilen sich die Zwischenbilder
const N: u32 = 256;
/// Fenster für das Kielwasser: Zellen und Meter je Kante, wie im Shader
const WAKE_N: u32 = 512;
const WAKE: f32 = 384.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OceanGpu {
    shelf: u64,
    trails: u64,
    points: u64,
    moves: [u32; 2],
    tilts: [u32; 2],
    foam: u32,
    wake: u32,
    trails_n: u32,
    edge: [f32; 2],
    corner: [f32; 2],
    wind: [f32; 2],
    wake_at: [f32; 2],
    height: f32,
    peak: f32,
    ripple: f32,
    rough: f32,
    limit: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailGpu {
    lo: [f32; 2],
    hi: [f32; 2],
    first: u32,
    count: u32,
    wide: f32,
    pad: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    o: u64,
    bins: u64,
    v: [u32; 4],
    field: u32,
    turn: f32,
    sharp: f32,
    dt: f32,
    fresh: u32,
    pad: u32,
}

pub struct Ocean {
    /// Je Feld: Verschiebung, Steigung
    maps: [[Image; 2]; 2],
    foam: [Image; 2],
    wake: Image,
    bins: Kept<Bin>,
    shelf: Kept<f32>,
    /// Uhr des Spiels in jedem der beiden Bilder für den Schaum, `None`: Es ist noch leer. Ein Standbild zeichnet manches
    /// Bild noch einmal mit derselben Nummer, dann ist das letzte Bild nicht das davor
    time: [Option<f32>; 2],
    /// Was die Schritte dieses Bildes brauchen
    step: Push,
    trails: u32,
}
impl Ocean {
    pub fn new(g: &Gpu) -> Result<Self> {
        let map = |name: &str| g.image(&ImageDesc::d2(name, F16, N, N).mips(9).storage());
        let pair = |name: &str| -> Result<[Image; 2]> { Ok([map(name)?, map(name)?]) };
        Ok(Self {
            maps: [pair("sea waves")?, pair("sea waves")?],
            foam: pair("sea foam")?,
            wake: g.image(&ImageDesc::d2("sea wakes", F16, WAKE_N, WAKE_N).storage())?,
            bins: Kept::default(),
            shelf: Kept::default(),
            time: [None; 2],
            step: Push::zeroed(),
            trails: 0,
        })
    }
    /// Beschreibung für die Shader. Rückgabe: ihre Adresse in diesem Bild
    pub fn follow(&mut self, cmd: &Cmd, v: &View, s: &SeaView, cur: usize) -> Result<u64> {
        // In einem angehaltenen Spiel wächst kein Schaum
        let gone = self.time[1 - cur].map(|t| v.time - t);
        let fresh = gone.is_none_or(|t| !(0.0..=0.5).contains(&t)) as u32;
        let dt = gone.unwrap_or(0.0).clamp(0.0, 0.1);
        self.time[cur] = Some(v.time);
        let (trails, points) = lay(&s.wakes);
        self.trails = trails.len() as u32;
        let cell = WAKE / WAKE_N as f32;
        let wake_at = ((Vec2::new(v.cam.pos.x, v.cam.pos.z) - WAKE * 0.5) / cell).round() * cell;
        let (shelf, corner) = match &s.shelf {
            Some(k) => (self.shelf.at(cmd, &k.list)?, k.corner),
            None => (0, Vec2::ZERO),
        };
        let of = |k: usize| [self.maps[0][k].tex, self.maps[1][k].tex];
        let o = cmd.data(&[OceanGpu {
            shelf,
            trails: if trails.is_empty() { 0 } else { cmd.data(&trails) },
            points: if points.is_empty() { 0 } else { cmd.data(&points) },
            moves: of(0),
            tilts: of(1),
            foam: self.foam[cur].tex,
            wake: if trails.is_empty() { u32::MAX } else { self.wake.tex },
            trails_n: self.trails,
            edge: SEA_EDGE,
            corner: corner.into(),
            wind: s.wind.normalize_or(Vec2::X).into(),
            wake_at: wake_at.into(),
            height: s.start.height,
            peak: s.start.length,
            ripple: s.start.ripple,
            rough: s.start.rough,
            limit: s.start.limit * s.start.short.max(0.05),
        }]);
        let bins = self.bins.at(cmd, &s.start.bins)?;
        self.step = Push { o, bins, turn: s.turn, sharp: s.sharp, dt, fresh, ..Zeroable::zeroed() };
        Ok(o)
    }
}
/// Spuren mit dem Rechteck, in dem man sie sieht, und alle Punkte hintereinander
fn lay(wakes: &[Trail]) -> (Vec<TrailGpu>, Vec<[f32; 4]>) {
    let mut points = vec![];
    let mut trails = vec![];
    for t in wakes.iter().filter(|t| t.points.len() > 1) {
        let at = |p: &[f32; 4]| Vec2::new(p[0], p[1]);
        let long: f32 = t.points.windows(2).map(|w| at(&w[0]).distance(at(&w[1]))).sum();
        // Der Keil hinter einem Boot öffnet sich auf jeder Seite um 19,5°
        let reach = long * 0.36 + t.wide * 3.0;
        let (lo, hi) = t.points.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), p| {
            let p = at(p);
            (lo.min(p), hi.max(p))
        });
        trails.push(TrailGpu {
            lo: (lo - reach).into(),
            hi: (hi + reach).into(),
            first: points.len() as u32,
            count: t.points.len() as u32,
            wide: t.wide,
            pad: 0.0,
        });
        points.extend_from_slice(&t.points);
    }
    (trails, points)
}

pub struct Pipes {
    start: Pipe,
    foam: Pipe,
    wake: Pipe,
}
impl Pipes {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "water_ocean_step.slang";
        Self {
            start: pl.compute(file, "ocean_start"),
            foam: pl.compute(file, "ocean_foam"),
            wake: pl.compute(file, "ocean_wake"),
        }
    }
    /// Läuft vor dem Fenster für bewegtes Wasser, das schon Wellen am Strand braucht. `work`: Zwischenbilder der
    /// kleinen Wellen, die später im Bild neu entstehen
    pub fn record(&self, cmd: &Cmd, x: &Ctx, o: &Ocean, work: &[[Image; 2]], waves: &Waves) {
        let base = Push { f: x.f, ..o.step };
        let work = &work[..o.maps.len()];
        cmd.storage(&work.iter().flatten().collect::<Vec<_>>());
        for (c, w) in work.iter().enumerate() {
            let q = Push { v: [w[0].rw[0], w[1].rw[0], 0, 0], field: c as u32, ..base };
            cmd.dispatch_px(x.pl.get(self.start), &q, N, N);
        }
        waves.back(cmd, x, work);
        for (w, m) in work.iter().flatten().zip(o.maps.iter().flatten()) {
            cmd.blit(w, m);
            mips(cmd, m);
        }
        cmd.sampled(&o.maps.iter().flatten().collect::<Vec<_>>());

        let (old, new) = (&o.foam[x.old], &o.foam[x.cur]);
        cmd.sampled(&[old]).storage(&[new]);
        let q = Push { v: [o.maps[1][1].tex, old.tex, 0, new.rw[0]], ..base };
        cmd.dispatch_px(x.pl.get(self.foam), &q, N, N);
        if o.trails > 0 {
            cmd.storage(&[&o.wake]);
            let q = Push { v: [0, 0, 0, o.wake.rw[0]], ..base };
            cmd.dispatch_px(x.pl.get(self.wake), &q, WAKE_N, WAKE_N);
            cmd.sampled(&[&o.wake]);
        }
        mips(cmd, new);
        cmd.sampled(&[new]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trails_lie_one_after_another() {
        let one = |x: f32| Trail { wide: 2.0, points: vec![[x, 0.0, 5.0, 0.0], [x - 100.0, 0.0, 5.0, 20.0]] };
        let short = Trail { wide: 2.0, points: vec![[0.0; 4]] };
        let (t, p) = lay(&[one(50.0), short, one(500.0)]);
        assert!(t.len() == 2 && p.len() == 4 && t[1].first == 2 && t[1].count == 2);
        // Am Ende der Spur ist der Keil am breitesten und muss noch ins Rechteck passen
        assert!(t[0].lo[1] < -100.0 * 0.3535 && t[0].hi[1] > 100.0 * 0.3535);
    }
}
