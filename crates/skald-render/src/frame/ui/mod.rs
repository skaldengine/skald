mod bare;
mod painted;
mod place;
mod plain;
mod raster;

use super::{
    Ctx,
    picture::Picture,
    pipes::{F16, overlay},
};
use crate::{Sheet, UiFrame, UiItem, View, gpu_types::FrameGpu, res::Resources};
use anyhow::Result;
use bare::Bare;
use bytemuck::{Pod, Zeroable};
use painted::Painted;
use plain::Plain;
use skald_gpu::{Attach, Cmd, Gpu, Image, ImageDesc, Menus, Pipe, Pipelines, vk};
use std::{collections::HashMap, sync::Once};

const FONT: u32 = 1;
const VERTICAL: u32 = 2;
const LETTER: u32 = 4;
const PICTURE: u32 = 5;
const OWN: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct UiPush {
    pub(super) items: u64,
    pub(super) frames: u64,
    pub(super) f: u64,
    pub(super) size: [f32; 2],
    pub(super) font: u32,
    pub(super) depth: u32,
}

#[derive(Clone, Copy)]
pub struct Font<'a> {
    pub tex: u32,
    pub px: Option<&'a Sheet>,
}
#[derive(Clone, Copy, PartialEq, Hash, Debug)]
enum Source {
    Font,
    Sheet(u32),
}
#[derive(Default)]
struct Sheets(HashMap<u64, Image>);
impl Sheets {
    fn tex(&self, v: &View, from: Source, font: Font) -> u32 {
        let Source::Sheet(n) = from else { return font.tex };
        let sheet = n.checked_sub(1).and_then(|s| v.sheets.get(s as usize));
        sheet.and_then(|s| self.0.get(&s.id)).map_or(0, |i| i.tex)
    }
}

pub struct Ui {
    pipe: Pipe,
    wide: Pipe,
    plain: Plain,
    bare: Bare,
    painted: Painted,
    sheets: Sheets,
    idle: HashMap<u64, u32>,
}
impl Ui {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Self {
        let way = gpu.menus();
        let mut pipe = |name, format| {
            let d = overlay(name, "ui.slang", ["vs", "fs"], format);
            if way == Menus::Rich { pl.add(d) } else { pl.later(d) }
        };
        let (pipe, wide) = (pipe("ui", vk::Format::R8G8B8A8_UNORM), pipe("ui hdr", F16));
        let plain = Plain::new(pl, way == Menus::Plain);
        let bare = Bare::new(pl, way == Menus::Bare);
        let painted = Painted::new(pl, way == Menus::Painted);
        Self { pipe, wide, plain, bare, painted, sheets: Sheets::default(), idle: HashMap::new() }
    }
    fn simple(&self, cmd: &Cmd, pl: &Pipelines, v: &View, font: Font, on: &Picture, size: [u32; 2]) -> Result<bool> {
        let (way, all) = (cmd.gpu.menus(), (&self.sheets, font));
        if way != Menus::Rich && v.ui.iter().any(|i| i.kind == OWN) {
            static SAID: Once = Once::new();
            SAID.call_once(|| {
                log::warn!("This graphics card draws menus in a simple way, without shaders of the game.")
            });
        }
        let to = (&**on, size.map(|s| s as f32));
        match way {
            Menus::Rich => return Ok(false),
            Menus::Plain => self.plain.draw(cmd, pl, v, all, to),
            Menus::Bare => self.bare.draw(cmd, pl, v, all, to),
            Menus::Painted => self.painted.draw(cmd, pl, v, font, on, size)?,
        }
        Ok(true)
    }
    pub fn renew(&mut self, cmd: &Cmd, v: &View) -> Result<()> {
        for s in &v.sheets {
            self.fetch(cmd, s)?;
        }
        if self.sheets.0.len() > v.sheets.len() {
            self.forget(cmd, v);
        }
        Ok(())
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, font: Font, on: &Picture) -> Result<()> {
        let whole = x.v.part.map_or(x.t.out, |p| p.whole);
        if x.v.ui.is_empty() {
            return Ok(());
        }
        cmd.mark(Menus::STEP);
        if self.simple(cmd, x.pl, x.v, font, on, whole)? {
            return Ok(());
        }
        let depth = &x.t.depth[x.cur];
        if x.v.frames.iter().any(|f| f.hide > 0.0) {
            cmd.sampled(&[depth]);
        }
        let up = UiPush {
            items: self.items(cmd, x.v, x.looks[5]),
            frames: if x.v.frames.is_empty() { 0 } else { cmd.data(&x.v.frames) },
            f: x.f,
            size: whole.map(|v| v as f32),
            font: font.tex,
            depth: depth.tex,
        };
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            c.bind(x.pl.get(if x.t.full.wide { self.wide } else { self.pipe }), &up);
            if let Some(p) = x.v.part {
                c.part_of(p.at, p.whole);
            }
            c.draw(x.v.ui.len() as u32 * 6, 1);
        });
        Ok(())
    }
    pub fn over(&self, cmd: &Cmd, pl: &Pipelines, v: &View, (font, f): (Font, u64), on: &Picture) -> Result<()> {
        if v.ui.is_empty() {
            return Ok(());
        }
        cmd.mark(Menus::STEP);
        if self.simple(cmd, pl, v, font, on, [on.w(), on.h()])? {
            return Ok(());
        }
        let frames: Vec<_> = v.frames.iter().map(|f| UiFrame { hide: 0.0, ..*f }).collect();
        let up = UiPush {
            items: self.items(cmd, v, 0),
            frames: if frames.is_empty() { 0 } else { cmd.data(&frames) },
            f,
            size: [on.w() as f32, on.h() as f32],
            font: font.tex,
            depth: font.tex,
        };
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            c.bind(pl.get(if on.format == F16 { self.wide } else { self.pipe }), &up);
            c.draw(v.ui.len() as u32 * 6, 1);
        });
        Ok(())
    }
    fn fetch(&mut self, cmd: &Cmd, s: &Sheet) -> Result<()> {
        let mut i = s.lock();
        let Some(img) = self.sheets.0.get(&s.id) else {
            let format = if s.bytes == 1 { vk::Format::R8_UNORM } else { vk::Format::R8G8B8A8_UNORM };
            let d = ImageDesc::d2("sheet", format, s.size[0], s.size[1]).mips(i.offsets.len() as u32);
            let img = cmd.gpu.image(&d)?;
            cmd.gpu.fill_image(&img, &i.px, &i.offsets)?;
            i.changes();
            cmd.sampled(&[&img]);
            self.sheets.0.insert(s.id, img);
            return Ok(());
        };
        let todo = i.changes();
        let (w, b) = (s.size[0] as usize, s.bytes as usize);
        for at in &todo {
            let row = |y: u32| {
                let o = ((at[1] + y) as usize * w + at[0] as usize) * b;
                &i.px[o..o + at[2] as usize * b]
            };
            let part: Vec<u8> = (0..at[3]).flat_map(|y| row(y).iter().copied()).collect();
            cmd.patch_image(img, *at, &part);
        }
        if !todo.is_empty() {
            cmd.sampled(&[img]);
        }
        Ok(())
    }
    fn forget(&mut self, cmd: &Cmd, v: &View) {
        let used = |id: &u64| v.sheets.iter().any(|s| s.id == *id);
        let ids: Vec<u64> = self.sheets.0.keys().copied().collect();
        for id in ids {
            let n = self.idle.entry(id).or_default();
            *n = if used(&id) { 0 } else { *n + 1 };
            if *n > 600 {
                self.idle.remove(&id);
                self.sheets.0.remove(&id).into_iter().for_each(|i| cmd.gpu.destroy_image(i));
            }
        }
    }
    fn items(&self, cmd: &Cmd, v: &View, own: u32) -> u64 {
        let ids: Vec<u32> = v.sheets.iter().map(|s| self.sheets.0.get(&s.id).map_or(0, |i| i.tex)).collect();
        if ids.is_empty() && v.ui_looks.is_empty() {
            return cmd.data(&v.ui);
        }
        let sheet = |i: &UiItem| if i.sheet == 0 { 0 } else { ids[i.sheet as usize - 1] };
        let put = |i: &UiItem| UiItem { sheet: sheet(i), own: own + i.own, ..*i };
        cmd.data(&v.ui.iter().map(put).collect::<Vec<_>>())
    }
}
pub(crate) fn alone(cmd: &Cmd, res: &Resources, v: &View) -> u64 {
    if v.ui_looks.is_empty() {
        return 0;
    }
    let own = cmd.data(&res.only_ui(v));
    cmd.data(&[FrameGpu { own, time: v.time, ..Zeroable::zeroed() }])
}
