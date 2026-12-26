use super::{Ctx, picture::Picture};
use crate::Renderer;
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    field: u64,
    depth: u32,
    motion: u32,
    old_depth: u32,
    before: u32,
    now: u32,
    pyramid: u32,
    dst: u32,
    level: u32,
    blind: u32,
    pad: u32,
}

pub struct Between {
    clean: [Image; 2],
    pub mid: Picture,
    pyramid: Image,
    field: Buffer,
}
impl Between {
    fn new(g: &Gpu, like: &Image) -> Result<Self> {
        let (w, h) = (like.w(), like.h());
        let full = ImageDesc::d2("framegen picture", like.format, w, h);
        let f16 = vk::Format::R16G16B16A16_SFLOAT;
        Ok(Self {
            clean: [g.image(&full)?, g.image(&full)?],
            mid: Picture::new(g, "framegen picture", like.format, [w, h])?,
            pyramid: g.image(&ImageDesc::d2("framegen motion", f16, w / 4, h / 4).mips(7).storage())?,
            field: g.gpu_buffer("framegen field", (w + 8) as u64 * (h + 8) as u64 * 4)?,
        })
    }
    pub fn free(self, g: &Gpu) {
        self.clean.into_iter().chain([self.pyramid]).for_each(|i| g.destroy_image(i));
        g.destroy_buffer(self.field);
    }
}

pub struct FrameGen {
    scatter: Pipe,
    fill: Pipe,
    blend: Pipe,
    ready: bool,
    pub made: bool,
}
impl FrameGen {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "framegen.slang";
        let [scatter, fill, blend] = ["fg_scatter", "fg_fill", "fg_blend"].map(|e| pl.compute(file, e));
        Self { scatter, fill, blend, ready: false, made: false }
    }
    pub fn record<'a>(&mut self, cmd: &mut Cmd, x: &Ctx<'a>) -> Option<&'a Picture> {
        let Some(b) = &x.t.full.between else {
            (self.ready, self.made) = (false, false);
            return None;
        };
        cmd.scope("frame generation", |cmd| {
            cmd.blit(&x.t.full.ldr, &b.clean[x.cur]);
            self.made = std::mem::replace(&mut self.ready, true) && x.reset != 1;
            if self.made {
                self.mix(cmd, x, b);
            }
        });
        self.made.then_some(&b.mid)
    }
    fn mix(&self, cmd: &Cmd, x: &Ctx, b: &Between) {
        let (t, [w, h]) = (x.t, x.t.res);
        let [depth, was] = [x.cur, x.old].map(|i| &t.depth[i]);
        let p = Push {
            f: x.f,
            field: b.field.addr,
            depth: depth.tex,
            motion: t.motion.tex,
            old_depth: was.tex,
            before: b.clean[x.old].tex,
            now: b.clean[x.cur].tex,
            pyramid: b.pyramid.tex,
            blind: (x.reset == 2) as u32,
            ..Zeroable::zeroed()
        };
        cmd.sampled(&[depth, &t.motion]);
        cmd.fill(&b.field, 0, w as u64 * h as u64 * 4, 0);
        cmd.barrier();
        cmd.dispatch_px(x.pl.get(self.scatter), &p, w, h);
        cmd.barrier();
        let py = &b.pyramid;
        cmd.storage(&[py]);
        for level in 0..py.mips {
            let above = if level > 0 { py.rw[level as usize - 1] } else { 0 };
            let q = Push { level, dst: py.rw[level as usize], old_depth: above, ..p };
            cmd.dispatch_px(x.pl.get(self.fill), &q, (py.w() >> level).max(1), (py.h() >> level).max(1));
            cmd.storage(&[py]);
        }
        if x.reset != 2 {
            cmd.sampled(&[was]);
        }
        cmd.sampled(&[py, &b.clean[0], &b.clean[1]]).storage(&[b.mid.compute()]);
        cmd.dispatch_px(x.pl.get(self.blend), &Push { dst: b.mid.compute().rw[0], ..p }, t.out[0], t.out[1]);
        b.mid.done(cmd);
    }
}

impl Renderer {
    pub(crate) fn generate(&mut self, on: bool) -> Result<()> {
        let t = self.t.as_mut().context("there are no render targets")?;
        if on && t.full.between.is_none() {
            t.full.between = Some(Between::new(&self.gpu, &t.full.ldr)?);
            self.passes.framegen.ready = false;
        } else if !on {
            t.full.between.take().into_iter().for_each(|b| b.free(&self.gpu));
        }
        Ok(())
    }
    pub fn capture_between(&self) -> Result<Option<(u32, u32, Vec<u8>)>> {
        let mid = self.t.as_ref().and_then(|t| t.full.between.as_ref()).filter(|_| self.passes.framegen.made);
        let wide = self.hdr.is_some();
        mid.map(|b| if wide { self.read_wide(&b.mid) } else { self.read(&b.mid) }).transpose()
    }
}
