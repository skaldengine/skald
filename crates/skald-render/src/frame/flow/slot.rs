//! Ein Strömungsgitter auf der Karte: seine Bilder, und wie es mit dem Feuer wandert.
use crate::{EffectGust, FLOW_TALL, FlowSource, FlowView, Tread, quality::Level};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd, Gpu, Image, ImageDesc, vk};

/// Länger als so ein Schritt springt der Rauch. Was darüber hinausgeht, fehlt ihm
const LONGEST: f32 = 0.05;
/// So viele Leute und Flügel rühren zugleich in einem Kasten
const TREADS: usize = 12;

/// Gegenstück: `FlowGrid` in shaders/flow_grid.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GridGpu {
    lo: [f32; 3],
    cell: f32,
    was: [f32; 3],
    was_cell: f32,
    n: [u32; 3],
    fresh: u32,
    wind: [f32; 3],
    dt: f32,
    sources: u64,
    gusts: u64,
    treads: u64,
    walls: u64,
    press: u64,
    sources_n: u32,
    gusts_n: u32,
    treads_n: u32,
    turn: u32,
    burn: f32,
    soot: f32,
    swell: f32,
    cool: f32,
    fade: f32,
    rise: f32,
    swirl: f32,
    share: f32,
    color: [f32; 3],
    density: f32,
    tint: [f32; 3],
    heat: f32,
    owed: f32,
    vel: u32,
    stuff: u32,
    light: u32,
}

/// Zellen auf jeder Achse. Teilbar durch acht, in der Höhe durch vier
pub fn cells(level: Level) -> [u32; 3] {
    let wide = level.of([32, 32, 40, 56, 72]);
    [wide, (wide as f32 * FLOW_TALL) as u32, wide]
}

pub struct Slot {
    /// Welcher Rauch, 0 = keiner
    pub id: u64,
    pub n: [u32; 3],
    /// Von jedem zwei: die Hälfte `at` gilt, in die andere wird gerechnet
    pub vel: [Image; 2],
    pub stuff: [Image; 2],
    pub light: [Image; 2],
    pub spin: Image,
    pub at: usize,
    walls: Buffer,
    press: Buffer,
    /// Wo das Gitter stehen soll, und wo es stand, als zuletzt gerechnet wurde
    lo: Vec3,
    cell: f32,
    was: Vec3,
    was_cell: f32,
    /// 1 = noch leer, 2 = weitergerückt
    fresh: u32,
    turn: u32,
    /// Sekunden seit dem letzten Schritt
    pub owed: f32,
}
impl Slot {
    pub fn new(gpu: &Gpu, n: [u32; 3]) -> Result<Self> {
        let img = |name, k: u32| {
            let d = ImageDesc::d3(name, vk::Format::R16G16B16A16_SFLOAT, n[0] / k, n[1] / k, n[2] / k);
            gpu.image(&d.storage())
        };
        let all = n.iter().map(|n| *n as u64).product::<u64>();
        Ok(Self {
            id: 0,
            n,
            vel: [img("smoke wind", 1)?, img("smoke wind", 1)?],
            stuff: [img("smoke", 1)?, img("smoke", 1)?],
            light: [img("light in smoke", 2)?, img("light in smoke", 2)?],
            spin: img("smoke swirls", 1)?,
            at: 0,
            walls: gpu.gpu_buffer("smoke walls", all * 4)?,
            press: gpu.gpu_buffer("smoke pressure", all * 8)?,
            lo: Vec3::ZERO,
            cell: 1.0,
            was: Vec3::ZERO,
            was_cell: 1.0,
            fresh: 1,
            turn: 0,
            owed: 0.0,
        })
    }
    /// Von vorn, für anderen Rauch
    pub fn begin(&mut self, f: &FlowView) {
        (self.id, self.fresh, self.turn, self.cell) = (f.id, 1, 0, 0.0);
        // Ein Feuer, das gerade ausbricht, wartet nicht
        self.owed = 1.0 / 60.0;
    }
    /// Dem Feuer nach, in ganzen Zellen: So bleibt der Rauch dabei scharf, und der Boden liegt weiter zwischen zweien
    pub fn follow(&mut self, f: &FlowView, dt: f32) {
        self.owed += dt;
        let cell = f.wide / self.n[0] as f32;
        let lo = f.foot - Vec3::new(f.wide * 0.5, cell, f.wide * 0.5);
        if (cell - self.cell).abs() > cell * 1e-3 {
            (self.lo, self.cell) = (lo, cell);
        } else if ((lo - self.lo) / cell).abs().max_element() > 1.5 {
            self.lo += ((lo - self.lo) / cell).round() * cell;
        }
        if self.fresh == 1 {
            (self.was, self.was_cell) = (self.lo, self.cell);
        } else if (self.lo, self.cell) != (self.was, self.was_cell) {
            self.fresh = 2;
        }
    }
    pub fn shift(&mut self, by: Vec3) {
        self.lo += by;
        self.was += by;
    }
    /// Gibt es schon etwas zu sehen?
    pub fn is_ready(&self) -> bool {
        self.fresh != 1
    }
    /// Ein Schritt ist gerechnet
    pub fn stepped(&mut self) {
        (self.was, self.was_cell, self.fresh, self.owed) = (self.lo, self.cell, 0, 0.0);
        self.turn += 1;
        self.at = 1 - self.at;
    }
    /// Alles für einen Rechenschritt
    pub fn to_step(&self, cmd: &Cmd, f: &FlowView, treads: &[Tread]) -> GridGpu {
        let near = self.near(treads);
        GridGpu {
            lo: self.lo.into(),
            cell: self.cell,
            fresh: self.fresh,
            dt: self.owed.min(LONGEST),
            sources: list::<FlowSource>(cmd, &f.sources),
            gusts: list::<EffectGust>(cmd, &f.gusts),
            treads: list(cmd, &near),
            sources_n: f.sources.len() as u32,
            gusts_n: f.gusts.len() as u32,
            treads_n: near.len() as u32,
            ..self.to_see(f)
        }
    }
    /// Alles zum Ansehen, dort, wo es zuletzt gerechnet wurde
    pub fn to_see(&self, f: &FlowView) -> GridGpu {
        let l = &f.look;
        GridGpu {
            lo: self.was.into(),
            cell: self.was_cell,
            was: self.was.into(),
            was_cell: self.was_cell,
            n: self.n,
            wind: f.wind.into(),
            walls: self.walls.addr,
            press: self.press.addr,
            turn: self.turn,
            burn: l.burn,
            soot: l.soot,
            swell: l.swell,
            cool: l.cool,
            fade: l.fade,
            rise: l.rise,
            swirl: l.swirl,
            share: f.share,
            color: l.color,
            density: l.density,
            tint: l.tint,
            heat: l.heat,
            owed: self.owed.min(LONGEST),
            vel: self.vel[self.at].tex,
            stuff: self.stuff[self.at].tex,
            light: self.light[self.at].tex,
            ..Zeroable::zeroed()
        }
    }
    /// Wer im Kasten geht. Gras, das eine Druckwelle umlegt, zählt dort nicht
    fn near(&self, treads: &[Tread]) -> Vec<Tread> {
        let size = Vec3::from(self.n.map(|n| n as f32)) * self.cell;
        let inside = |t: &&Tread| {
            let (p, r) = (Vec3::from(t.pos) - self.lo, t.radius + 1.0);
            t.vel != [0.0; 3] && p.cmpgt(Vec3::splat(-r)).all() && p.cmplt(size + r).all()
        };
        treads.iter().filter(inside).take(TREADS).copied().collect()
    }
}
/// Eine leere Liste hat keine Adresse
fn list<T: Pod>(cmd: &Cmd, v: &[T]) -> u64 {
    if v.is_empty() { cmd.data(&[T::zeroed()]) } else { cmd.data(v) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_grid_fits_the_groups_of_the_shaders() {
        for level in [Level::Low, Level::Medium, Level::High, Level::Ultra] {
            let [x, y, z] = cells(level);
            assert!(x % 8 == 0 && z % 8 == 0 && y % 4 == 0 && y as f32 == x as f32 * FLOW_TALL, "{x} {y} {z}");
        }
    }
}
