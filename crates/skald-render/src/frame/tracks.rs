//! Spuren im Schnee: eine Karte um die Kamera, in die Füße und Körper drücken und die langsam zuschneit.
use super::Ctx;
use crate::Stamp;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

const N: u32 = 2048;
/// Kante der Karte in Metern
pub const SIZE: f32 = 48.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailPush {
    s: u64,
    count: u32,
    src: u32,
    dst: u32,
    n: u32,
    center: [f32; 2],
    shift: [f32; 2],
    size: f32,
    heal: f32,
}

pub struct Tracks {
    pipe: Pipe,
    img: [Image; 2],
    pub center: Vec2,
}
impl Tracks {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let mk = |n| gpu.image(&ImageDesc::d2(n, vk::Format::R16G16_SFLOAT, N, N).storage());
        Ok(Self {
            pipe: pl.compute("trail.slang", "trails"),
            img: [mk("trail a")?, mk("trail b")?],
            center: Vec2::ZERO,
        })
    }
    pub fn now(&self, cur: usize) -> &Image {
        &self.img[cur]
    }

    /// Karte der Kamera nachführen, immer um ganze Zellen und sofort: Käme sie in großen Schritten nach, erschienen und
    /// verschwänden ferne Spuren auf einmal. `fresh`: alte Spuren vergessen. Rückgabe: Verschiebung als Anteil der Karte
    pub fn follow(&mut self, cam: Vec3, fresh: bool) -> [f32; 2] {
        let step = SIZE / N as f32;
        let want = Vec2::new(cam.x, cam.z);
        if fresh {
            self.center = (want / step).round() * step;
            return [9.0, 9.0];
        }
        let way = ((want - self.center) / step).round();
        self.center += way * step;
        (way / N as f32).to_array()
    }

    pub fn record(&self, cmd: &Cmd, x: &Ctx, shift: [f32; 2]) {
        let (v, new, old) = (x.v, &self.img[x.cur], &self.img[x.old]);
        let stamps: Vec<Stamp> = if v.stamps.is_empty() { vec![Stamp::zeroed()] } else { v.stamps.clone() };
        cmd.sampled(&[old]).storage(&[new]);
        let p = TrailPush {
            s: cmd.data(&stamps),
            count: v.stamps.len() as u32,
            src: old.tex,
            dst: new.rw[0],
            n: N,
            center: self.center.into(),
            shift,
            size: SIZE,
            heal: x.last.passed(v) * (0.0006 * v.env.snowfall + v.trail_heal),
        };
        cmd.dispatch_px(x.pl.get(self.pipe), &p, N, N);
    }
}
