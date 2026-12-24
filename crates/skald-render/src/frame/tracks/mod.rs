//! Spuren im Schnee: eine Karte um die Kamera, in die Füße und Körper drücken und die langsam zuschneit.
//!
//! Die Karte liegt wie eine endlose Kachel in der Welt: Geht die Kamera weiter, bleibt stehen, was schon da ist, nur am
//! Rand kommt Neues dazu, und die früheren Abdrücke kehren aus dem Gedächtnis zurück, siehe `marks/`. Gerechnet wird je
//! Bild in den wenigen Kacheln, in denen sich etwas ändert.
mod map;

use super::Ctx;
use crate::Stamp;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
pub use map::{Map, SIZE};
use map::{N, TILE};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailPush {
    s: u64,
    tiles: u64,
    img: u32,
    pad: u32,
    at: [i32; 2],
    way: [i32; 2],
    center: [f32; 2],
    size: f32,
    more: u32,
}

pub struct Tracks {
    pipe: Pipe,
    pub img: Image,
    pub map: Map,
}
impl Tracks {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let desc = ImageDesc::d2("tracks", vk::Format::R16G16_SFLOAT, N as u32, N as u32).storage();
        Ok(Self { pipe: pl.compute("trail.slang", "trails"), img: gpu.image(&desc)?, map: Map::default() })
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let m = &mut self.map;
        if m.blank {
            return;
        }
        if std::mem::take(&mut m.stale) {
            cmd.clear(&self.img);
        }
        let (tiles, mut stamps) = m.work();
        if tiles.is_empty() {
            return;
        }
        if stamps.is_empty() {
            stamps.push(Stamp::zeroed());
        }
        cmd.storage(&[&self.img]);
        let p = TrailPush {
            s: cmd.data(&stamps),
            tiles: cmd.data(&tiles),
            img: self.img.rw[0],
            pad: 0,
            at: m.at.into(),
            way: m.way.into(),
            center: m.center.into(),
            size: SIZE,
            more: 0,
        };
        let groups = TILE as u32 / 8;
        cmd.dispatch(x.pl.get(self.pipe), &p, [tiles.len() as u32 * groups, groups, 1]);
    }
}
