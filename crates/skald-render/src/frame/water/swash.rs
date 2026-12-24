//! Bewegtes Wasser im Bild: ein Fenster vor der Kamera, in dem Spiegel, Strömung, Schaum und Nässe fein aufgelöst sind,
//! und die Karte aller Wasserstände, wie sie jetzt sind. Entsteht erst, wenn eine Szene solches Wasser hat.
use super::{
    super::{
        Ctx,
        kept::Kept,
        mips::mips,
        pipes::{F16, ids},
    },
    bed::Bed,
};
use crate::{
    View,
    water::{Cell, Fall, Hull, Live, Tide},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// Zellen und Meter je Kante
const N: u32 = 768;
const SIZE: f32 = 96.0;
/// Kante des Schaummusters in Punkten, wie im Shader
const LACE: u32 = 1024;
const STEP: f32 = SIZE / N as f32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LiveGpu {
    cells: u64,
    trains: u64,
    corner: [f32; 2],
    cell: f32,
    n: [u32; 2],
    trains_n: u32,
    level: f32,
    open: u32,
    rest: f32,
    lift: f32,
    area: [f32; 4],
    lo: [f32; 2],
    hi: [f32; 2],
    ocean: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TideGpu {
    list: u64,
    hulls: u64,
    hulls_n: u32,
    main: u32,
    corner: [f32; 2],
    size: f32,
    base: f32,
    level: u32,
    stream: u32,
    wash: u32,
    n: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    t: u64,
    drops: u64,
    shift: [f32; 2],
    drops_n: u32,
    fresh: u32,
    v: [u32; 4],
    corner: [f32; 2],
    step: f32,
    n: u32,
    dt: f32,
    pad: u32,
}

/// Was in einem der beiden Bilder für den Schaum steht. Jedes merkt sich das selbst: Ein Standbild zeichnet manches Bild
/// noch einmal mit derselben Nummer, dann ist das letzte Bild nicht das davor
#[derive(Clone, Copy, Default)]
struct Was {
    full: bool,
    corner: Vec2,
    main: usize,
    base: f32,
    /// Uhr des Spiels
    time: f32,
}

/// Bilder des Fensters. Eines für alle Szenen
pub struct Swash {
    level: Image,
    stream: Image,
    wash: [Image; 2],
    pub map: Image,
    /// Muster des Schaums, entsteht im ersten Bild
    pub lace: Image,
    baked: bool,
    corner: Vec2,
    slip: Vec2,
    base: f32,
    was: [Was; 2],
    /// Der alte Schaum gilt nicht
    fresh: bool,
    /// So lange lief die Uhr seit dem alten Schaum. In einem angehaltenen Spiel wächst keiner
    dt: f32,
    /// So viele Zellen liegt er daneben
    way: Vec2,
    /// Adresse der Beschreibung in diesem Bild, 0 = nichts bewegt sich
    pub tide: u64,
    /// Zellen jedes Gewässers
    cells: Vec<Kept<Cell>>,
}
impl Swash {
    pub fn new(g: &Gpu) -> Result<Self> {
        let one = |name: &str, f, n| g.image(&ImageDesc::d2(name, f, n, n).storage());
        Ok(Self {
            level: one("swash level", vk::Format::R32G32_SFLOAT, N)?,
            stream: one("swash stream", F16, N)?,
            wash: [one("swash foam", F16, N)?, one("swash foam", F16, N)?],
            map: one("water levels", vk::Format::R32_SFLOAT, 1024)?,
            lace: g.image(&ImageDesc::d2("foam lace", vk::Format::R8G8_UNORM, LACE, LACE).mips(10).storage())?,
            baked: false,
            corner: Vec2::ZERO,
            slip: Vec2::ZERO,
            base: 0.0,
            was: Default::default(),
            fresh: true,
            dt: 0.0,
            way: Vec2::ZERO,
            tide: 0,
            cells: vec![],
        })
    }
    pub fn shift(&mut self, by: Vec2) {
        self.slip = (self.slip + by).rem_euclid(Vec2::splat(STEP * 8.0));
        self.corner += by;
        self.was.iter_mut().for_each(|w| w.corner += by);
    }
    /// Nässe für die Materialien: Bild, dann Ecke, 1/Kante und Nullpunkt der Höhen
    pub fn damp(&self, cur: usize) -> (u32, [f32; 4]) {
        (self.wash[cur].tex, [self.corner.x, self.corner.y, 1.0 / SIZE, self.base])
    }

    /// Wasserfälle enden dort, wo das Wasser jetzt steht
    pub fn falls(&self, bed: &Bed, t: &Tide) -> Vec<Fall> {
        let mut all = bed.fall_list.clone();
        for f in &mut all {
            f.base[1] = t.level(f.base[0], f.base[2], f.base[1]).unwrap_or(f.base[1]);
        }
        all
    }
    /// Fenster vor die Kamera schieben und beschreiben, was sich bewegt. Kommt vor allem anderen im Bild.
    /// `ocean`: Adresse des offenen Meeres, 0 = keins
    pub fn follow(&mut self, cmd: &Cmd, v: &View, bed: &Bed, t: &Tide, ocean: u64, cur: usize) -> Result<()> {
        let look = (v.cam.target - v.cam.pos).normalize_or(Vec3::NEG_Z);
        let ahead = v.cam.pos + look * SIZE * 0.3;
        let to = Vec2::new(ahead.x, ahead.z) - SIZE * 0.5 - self.slip;
        let corner = (to / STEP / 8.0).round() * 8.0 * STEP + self.slip;
        let list: Vec<_> = bed.set.list.iter().zip(&t.list).map(|(d, l)| (d, l)).collect();
        let main = main(&list, v.cam.pos).unwrap_or(0);
        // Ein Schnitt an derselben Stelle behält den Schaum, ein Neuanfang nicht
        let was = self.was[1 - cur];
        let gone = v.time - was.time;
        self.dt = gone.clamp(0.0, 0.1);
        self.way = ((corner - was.corner) / STEP).round();
        let far = self.way.abs().max_element() > N as f32 * 0.9;
        // Nach einer Pause ist es vielleicht das Wasser einer anderen Szene
        self.fresh = !was.full || !(0.0..=0.5).contains(&gone) || main != was.main || far;
        self.base = if self.fresh { list.get(main).map_or(0.0, |w| w.0.pos.y) } else { was.base };
        self.corner = corner;
        self.was[cur] = Was { full: true, corner, main, base: self.base, time: v.time };
        self.cells.resize_with(list.len(), Kept::default);
        let all = list.iter().zip(&mut self.cells);
        let live: Vec<_> = all.map(|((d, l), kept)| pack(cmd, d, l, ocean, kept)).collect::<Result<_>>()?;
        let hulls = if t.hulls.is_empty() { vec![Hull::zeroed()] } else { t.hulls.clone() };
        self.tide = cmd.data(&[TideGpu {
            list: cmd.data(&live),
            hulls: cmd.data(&hulls),
            hulls_n: t.hulls.len() as u32,
            main: main as u32,
            corner: corner.into(),
            size: SIZE,
            base: self.base,
            level: self.level.tex,
            stream: self.stream.tex,
            wash: self.wash[cur].tex,
            n: N,
        }]);
        Ok(())
    }
}
/// Welches Gewässer liegt im Fenster? Das nächste unter oder über der Kamera, das sich bewegt
fn main(list: &[(&crate::WaterDesc, &Live)], eye: Vec3) -> Option<usize> {
    let far = |(d, l): &(&crate::WaterDesc, &Live)| {
        let away = ((Vec2::new(eye.x, eye.z) - Vec2::new(d.pos.x, d.pos.z)).abs() - Vec2::from(d.size) * 0.5)
            .max(Vec2::ZERO)
            .length();
        let outside = (l.span[0] - eye.y).max(eye.y - l.span[1] - 3.0).max(0.0);
        away + outside * 3.0 + (d.pos.y + l.lift - eye.y).abs() * 0.1
    };
    let moving = list.iter().enumerate().filter(|w| w.1.1.moves());
    moving.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|w| w.0)
}
fn pack(cmd: &Cmd, d: &crate::WaterDesc, l: &Live, ocean: u64, kept: &mut Kept<Cell>) -> Result<LiveGpu> {
    let (mid, half) = (Vec2::new(d.pos.x, d.pos.z), Vec2::from(d.size) * 0.5);
    let mut g = LiveGpu {
        trains: if l.trains.is_empty() { 0 } else { cmd.data(&l.trains) },
        trains_n: l.trains.len() as u32,
        level: d.pos.y + l.lift,
        open: l.open as u32,
        rest: d.pos.y,
        lift: l.lift,
        area: l.area,
        lo: (mid - half).into(),
        hi: (mid + half).into(),
        ocean: if l.sea { ocean } else { 0 },
        ..Zeroable::zeroed()
    };
    if let Some(c) = &l.cells {
        (g.cells, g.corner, g.cell, g.n) = (kept.at(cmd, &c.list)?, c.corner, c.cell, c.n);
    }
    Ok(g)
}

pub struct Pipes {
    level: Pipe,
    foam: Pipe,
    map: Pipe,
    bake: Pipe,
}
impl Pipes {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "water_swash.slang";
        Self {
            level: pl.compute(file, "swash_level"),
            foam: pl.compute(file, "swash_foam"),
            map: pl.compute(file, "swash_map"),
            bake: pl.compute("water_bake.slang", "bake_lace"),
        }
    }
    /// Läuft vor der Geometrie: Die Materialien wollen schon wissen, was nass ist.
    pub fn record(&self, cmd: &Cmd, x: &Ctx, s: &mut Swash, bed: &Bed) {
        let v = x.v;
        if !std::mem::replace(&mut s.baked, true) {
            cmd.storage(&[&s.lace]);
            cmd.dispatch_px(x.pl.get(self.bake), &ids(x.f, &[s.lace.rw[0], LACE]), LACE, LACE);
            mips(cmd, &s.lace);
            cmd.sampled(&[&s.lace]);
        }
        let drops = if v.drops.is_empty() { vec![[0.0f32; 4]] } else { v.drops.clone() };
        let base = Push {
            f: x.f,
            t: s.tide,
            drops: cmd.data(&drops),
            shift: s.way.into(),
            drops_n: v.drops.len().min(24) as u32,
            fresh: s.fresh as u32,
            corner: bed.set.corner.into(),
            step: bed.set.step,
            n: bed.set.list.len() as u32,
            dt: s.dt,
            ..Zeroable::zeroed()
        };
        cmd.sampled(&[&s.wash[x.old]]).storage(&[&s.level, &s.stream, &s.wash[x.cur], &s.map]);
        let push = Push { v: [s.level.rw[0], s.stream.rw[0], 0, 0], ..base };
        cmd.dispatch_px(x.pl.get(self.level), &push, N, N);
        cmd.sampled(&[&s.level, &s.stream]);
        let foam = [s.level.tex, s.stream.tex, s.wash[x.old].tex, s.wash[x.cur].rw[0]];
        cmd.dispatch_px(x.pl.get(self.foam), &Push { v: foam, ..base }, N, N);
        let map = [bed.map.tex, s.map.rw[0], s.level.tex, 0];
        cmd.dispatch_px(x.pl.get(self.map), &Push { v: map, ..base }, 1024, 1024);
        cmd.sampled(&[&s.wash[x.cur], &s.map]);
    }
}
