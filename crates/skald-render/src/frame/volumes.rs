//! Rauch, Brand und Explosion als Bilderfolgen von Volumen, siehe shaders/effect_volume.slang. Ein grobes Gitter je Volumen
//! hält fest, wie viel Licht im Rauch ankommt, danach wandert der Blick hindurch. Ohne Volumen kostet es nichts.
use super::{Ctx, pipes::veil};
use crate::{Tread, VolumeTex, VolumeView};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Cmd, Image, ImageDesc, Pipe, Pipelines, vk};
use std::collections::HashMap;

/// So viele zugleich, die nächsten zählen
const MOST: usize = 8;
const CELLS: [u32; 3] = [32, 40, 32];

/// Gegenstück: `Vol` in shaders/effect_volume.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vol {
    pos: [f32; 3],
    frame: f32,
    half: [f32; 3],
    heat: f32,
    color: [f32; 3],
    density: f32,
    tint: [f32; 3],
    tex: u32,
    turn: [f32; 2],
    frames: u32,
    loops: u32,
    lean: [f32; 2],
    pad: [f32; 2],
    body: [f32; 3],
    body_r: f32,
}
/// Wer in der Nähe steht, drängt den Rauch zur Seite: Ort von der Mitte aus in Koordinaten des Kastens, Reichweite
fn body(v: &VolumeView, wide: f32, treads: &[Tread]) -> ([f32; 3], f32) {
    let half = v.height * 0.5;
    let into = |t: &Tread| {
        // Höhe der Brust, und der Sog bleibt etwas zurück
        let d = Vec3::from(t.pos) + Vec3::Y * 0.9 - Vec3::from(t.vel) * 0.12 - v.pos;
        let (x, z) = (d.x - v.lean[0] * d.y, d.z - v.lean[1] * d.y);
        let (c, s) = (v.yaw.cos(), v.yaw.sin());
        Vec3::new(x * c - z * s, d.y - half, x * s + z * c)
    };
    // Große Leiber sind dafür zu grob beschrieben
    let small = treads.iter().filter(|t| t.gust == 0.0 && t.radius < 2.0);
    let near = |(p, r): &(Vec3, f32)| p.x.abs() < wide + r && p.z.abs() < wide + r && p.y.abs() < half + 1.0;
    let first = small.map(|t| (into(t), t.radius * 0.7)).filter(near);
    let best = first.min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()));
    best.map_or(([0.0; 3], 0.0), |(p, r)| (p.into(), r))
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    v: u64,
    n: u32,
    depth: u32,
    cells_out: u32,
    cells: u32,
    /// Siehe `Glass::side`
    pane: u32,
    pad: u32,
}
pub struct Volumes {
    light: Pipe,
    draw: Pipe,
    cells: Option<Image>,
    now: Vec<Vol>,
}
impl Volumes {
    pub fn new(pl: &mut Pipelines) -> Self {
        let f = "effect_volume.slang";
        let draw = pl.add(veil("volumes", f, ["vol_vs", "vol_fs"]));
        Self { light: pl.compute(f, "vol_light"), draw, cells: None, now: vec![] }
    }
    /// Aussuchen, von fern nach nah ordnen, Licht im Rauch ausrechnen
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, tex: &HashMap<String, VolumeTex>) -> Result<()> {
        self.now.clear();
        let mut all: Vec<_> = x.v.volumes.iter().filter_map(|v| Some((v, tex.get(&v.file)?))).collect();
        if all.is_empty() {
            return Ok(());
        }
        let far = |v: &VolumeView| v.pos.distance_squared(x.eye.pos);
        all.sort_by(|a, b| far(b.0).total_cmp(&far(a.0)));
        all.drain(..all.len().saturating_sub(MOST));
        self.now.extend(all.iter().map(|(v, t)| {
            let last = if v.loops { t.frames } else { t.frames - 1 } as f32;
            let wide = v.height * t.wide * 0.5;
            let (up, (body, body_r)) = (v.height * 0.5, body(v, wide, &x.v.treads));
            Vol {
                // Geneigt um seinen Fuß, nicht um seine Mitte
                pos: [v.pos.x + v.lean[0] * up, v.pos.y + up, v.pos.z + v.lean[1] * up],
                frame: (v.part * last).clamp(0.0, last),
                half: [wide, up, wide],
                heat: v.heat,
                color: v.color,
                density: v.density,
                tint: v.tint,
                tex: t.first,
                turn: [v.yaw.cos(), v.yaw.sin()],
                frames: t.frames,
                loops: v.loops as u32,
                lean: v.lean,
                pad: [0.0; 2],
                body,
                body_r,
            }
        }));
        if self.cells.is_none() {
            let d = ImageDesc::d3("light in smoke", vk::Format::R8G8B8A8_UNORM, CELLS[0], CELLS[1], CELLS[2] * 8);
            self.cells = Some(cmd.gpu.image(&d.storage())?);
        }
        let cells = self.cells.as_ref().unwrap();
        cmd.scope("volumes", |cmd| {
            cmd.storage(&[cells]);
            let g = [CELLS[0] / 4, CELLS[1] / 4, CELLS[2] / 4 * self.now.len() as u32];
            cmd.dispatch(x.pl.get(self.light), &self.push(cmd, x), g);
            cmd.sampled(&[cells]);
        });
        Ok(())
    }
    fn push(&self, cmd: &Cmd, x: &Ctx) -> Push {
        let c = self.cells.as_ref().unwrap();
        let (cells_out, cells) = (c.rw[0], c.tex);
        let n = self.now.len() as u32;
        Push { f: x.f, v: cmd.data(&self.now), n, depth: x.t.depth[x.cur].tex, cells_out, cells, pane: 0, pad: 0 }
    }
    pub fn any(&self) -> bool {
        !self.now.is_empty()
    }
    /// Läuft mitten im Zeichnen der Partikel
    pub fn draw(&self, c: &Cmd, x: &Ctx, pane: u32) {
        if !self.now.is_empty() {
            c.bind(x.pl.get(self.draw), &Push { pane, ..self.push(c, x) });
            c.draw(self.now.len() as u32 * 36, 1);
        }
    }
}
