use super::{
    Font,
    bare::{Run, Vertex, cut},
    raster::paint,
};
use crate::{View, frame::picture::Picture};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Image, ImageDesc, Menus, Pipe, PipeDesc, Pipelines, vk};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Mutex,
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    menu: u32,
    below: u32,
    dst: u32,
    pad: u32,
    at: [u32; 2],
    size: [u32; 2],
}
struct Board {
    img: Image,
    px: Vec<u8>,
    seen: u64,
}
pub struct Painted {
    pipe: Pipe,
    board: Mutex<Option<Board>>,
}
impl Painted {
    pub fn new(pl: &mut Pipelines, used: bool) -> Self {
        let d = PipeDesc::compute("ui_painted.slang", Menus::PAINTED);
        Self { pipe: if used { pl.add(d) } else { pl.later(d) }, board: Mutex::new(None) }
    }
    pub fn draw(&self, cmd: &Cmd, pl: &Pipelines, v: &View, font: Font, on: &Picture, size: [u32; 2]) -> Result<()> {
        let (vertices, runs) = cut(v, size.map(|s| s as f32));
        if runs.is_empty() {
            return Ok(());
        }
        let mut board = self.board.lock().unwrap_or_else(|e| e.into_inner());
        if board.as_ref().is_none_or(|b| [b.img.w(), b.img.h()] != size) {
            let img = cmd.gpu.image(&ImageDesc::d2("menu", vk::Format::R8G8B8A8_UNORM, size[0], size[1]))?;
            *board = Some(Board { img, px: vec![0; (size[0] * size[1] * 4) as usize], seen: 0 });
        }
        let Some(b) = board.as_mut() else { return Ok(()) };
        let now = print(&vertices, &runs, v);
        if b.seen != now {
            paint(&mut b.px, size, (&vertices, &runs), &v.sheets, font.px);
            cmd.patch_image(&b.img, [0, 0, size[0], size[1]], &b.px);
            b.seen = now;
        }
        let to = on.compute();
        cmd.sampled(&[&b.img, on]).storage(&[to]);
        let [w, h] = [to.w(), to.h()];
        let at = v.part.map_or([0; 2], |p| p.at);
        let q = Push { menu: b.img.tex, below: on.tex, dst: to.rw[0], pad: 0, at, size: [w, h] };
        cmd.dispatch_px(pl.get(self.pipe), &q, w, h);
        on.done(cmd);
        Ok(())
    }
}
fn print(vertices: &[Vertex], runs: &[Run], v: &View) -> u64 {
    let mut h = DefaultHasher::new();
    bytemuck::cast_slice::<_, u8>(vertices).hash(&mut h);
    runs.iter().for_each(|r| (r.fill as u8, r.from, r.count).hash(&mut h));
    v.sheets.iter().for_each(|s| s.edition().hash(&mut h));
    h.finish().max(1)
}
