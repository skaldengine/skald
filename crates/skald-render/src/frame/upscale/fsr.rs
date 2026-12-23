//! AMD FSR 3.1, aus dem offenen Quelltext (MIT) nach Slang übertragen: läuft auf jeder Karte. Shader: fsr_*.slang
//! Es fehlt nur der Schärfer RCAS, das Schärfen macht für alle Verfahren die Nachbearbeitung.
use super::{
    super::{Ctx, Targets},
    FsrSet, Upscaler,
};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    info: u64,
    recon: u64,
    expo: u64,
    src: [u32; 12],
    dst: [u32; 6],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Info {
    jitter_old: [f32; 2],
    phases: f32,
    first: f32,
}

pub struct Fsr {
    prepare: Pipe,
    far: Pipe,
    change: Pipe,
    change_max: Pipe,
    react: Pipe,
    luma: Pipe,
    accumulate: Pipe,
    /// Versatz des letzten Bildes als Anteil am Bild
    jitter: Vec2,
}
impl Fsr {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            prepare: pl.compute("fsr_prepare.slang", "fsr_prepare"),
            far: pl.compute("fsr_prepare.slang", "fsr_far"),
            change: pl.compute("fsr_change.slang", "fsr_change"),
            change_max: pl.compute("fsr_change.slang", "fsr_change_max"),
            react: pl.compute("fsr_react.slang", "fsr_react"),
            luma: pl.compute("fsr_luma.slang", "fsr_luma"),
            accumulate: pl.compute("fsr_accumulate.slang", "fsr_accumulate"),
            jitter: Vec2::ZERO,
        }
    }
    /// Verlauf aus einer anderen Renderauflösung übernehmen. `fresh`: Es gibt keinen
    fn arrive(&self, cmd: &Cmd, s: &FsrSet, x: &Ctx, fresh: bool) {
        let old = s.moving.lock().unwrap().take();
        if let Some(from) = &old {
            from[x.old].all().iter().zip(s.past[x.old].all()).for_each(|(a, b)| cmd.blit(a, b));
        }
        // Die dünnen Linien ziehen nicht mit um: In ihrem neuen Bild steht noch irgendetwas
        if fresh || old.is_some() {
            cmd.clear(&s.lines);
        }
        old.into_iter().flatten().for_each(|p| p.free(&cmd.gpu));
        if fresh {
            s.past[x.old].all().iter().for_each(|i| cmd.clear(i));
        }
    }
}
impl Upscaler for Fsr {
    fn ready(&mut self, t: &Targets) -> Result<bool> {
        Ok(t.fsr.is_some())
    }
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> Result<()> {
        let (t, s) = (x.t, x.t.fsr.as_ref().context("there are no images for it")?);
        let (hdr, now, old) = (&t.hdr[x.cur], &s.past[x.cur], &s.past[x.old]);
        let res = Vec2::new(t.res[0] as f32, t.res[1] as f32);
        let ratio = t.out[0] as f32 / res.x;
        let info = Info {
            jitter_old: (self.jitter * res).into(),
            phases: (8.0 * ratio * ratio).ceil(),
            first: fresh as u32 as f32,
        };
        self.jitter = x.eye.jitter / res;
        let base = Push { f: x.f, info: cmd.data(&[info]), recon: s.recon.addr, expo: x.expo, ..Zeroable::zeroed() };
        let go = |cmd: &Cmd, pipe: Pipe, src: &[&Image], dst: &[&Image], size: [u32; 2], cell: u32| {
            let mut q = base;
            src.iter().zip(&mut q.src).for_each(|(i, s)| *s = i.tex);
            let to: Vec<u32> = dst.iter().flat_map(|i| i.rw.clone()).collect();
            q.dst[..to.len()].copy_from_slice(&to);
            cmd.sampled(src).storage(dst);
            cmd.dispatch(x.pl.get(pipe), &q, [size[0].div_ceil(cell), size[1].div_ceil(cell), 1]);
        };
        let (half, depth) = (t.res.map(|v| v / 2), &t.depth[x.cur]);
        self.arrive(cmd, s, x, fresh);
        cmd.fill(&s.recon, 0, s.recon.size, 0);
        cmd.barrier();
        go(cmd, self.prepare, &[depth, &t.motion, hdr], &[&s.near, &s.motion, &s.far, &now.luma], t.res, 8);
        cmd.barrier();
        go(cmd, self.far, &[&s.far], &[&s.far_half], half, 8);
        go(cmd, self.change, &[&s.motion, &now.luma, &old.luma], &[&s.change], half, 4);
        go(cmd, self.change_max, &[&s.change], &[&s.change_max], half, 8);
        let from = [&s.near, &s.motion, &t.mask, &s.change_max, &old.kept, &now.luma];
        go(cmd, self.react, &from, &[&s.masks, &now.kept, &s.lines], t.res, 8);
        go(cmd, self.luma, &[&s.motion, &s.masks, &now.luma, &old.hist], &[&now.hist, &s.flicker], t.res, 8);
        let from = [hdr, &s.motion, &s.masks, &s.flicker, &s.far_half, &t.full.taa[x.old]];
        go(cmd, self.accumulate, &from, &[&t.full.taa[x.cur], &s.lines], t.out, 8);
        Ok(())
    }
}
