use super::super::{CLOUDS_NONE, Ctx, pipes::F16};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};
use std::mem::replace;

pub const SHADE_SIZE: f32 = 16_000.0;
const SHADE: u32 = 256;
const PANO: [u32; 2] = [256, 128];
const BIG: [u32; 2] = [64, 128];
const FINE: u32 = 32;
const PLAN: u32 = 512;

pub struct Clouds {
    big: Pipe,
    fine: Pipe,
    plan: Pipe,
    trace: Pipe,
    join: Pipe,
    pano: Pipe,
    shade: Pipe,
    pub maps: Option<Maps>,
    pub view: Option<Sight>,
}
pub struct Maps {
    pub big: Image,
    pub fine: Image,
    pub plan: Image,
    pub shade: Image,
    pub pano: Image,
    ready: bool,
    bright: bool,
    open: bool,
}
pub struct Sight {
    out: [u32; 2],
    size: [u32; 2],
    rays: Image,
    rays_info: Image,
    pub join: [Image; 2],
    pub info: [Image; 2],
    fresh: bool,
    open: [bool; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    depth: u32,
    dst: [u32; 2],
    src: [u32; 2],
    hist: [u32; 2],
    steps: u32,
    size: [u32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Noise {
    f: u64,
    dst: u32,
    size: [u32; 3],
}

fn clear(x: &Ctx) -> bool {
    let a = &x.v.air.gpu;
    !a.clouded() && a.bank <= 0.0 && x.saves(CLOUDS_NONE)
}
pub fn shade_center(cam: Vec3, sun: Vec3, origin: Vec3) -> Vec2 {
    let cell = SHADE_SIZE / SHADE as f32;
    let from = Vec2::new(origin.x, origin.z);
    let p = Vec2::new(cam.x, cam.z) - Vec2::new(sun.x, sun.z) / sun.y.max(0.06) * cam.y;
    ((p - from) / cell).round() * cell + from
}

impl Clouds {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut noise = |e| pl.compute("cloud_noise.slang", e);
        let (big, fine, plan) = (noise("cloud_big"), noise("cloud_fine"), noise("cloud_plan"));
        let mut pipe = |e| pl.compute("cloud_view.slang", e);
        Self {
            big,
            fine,
            plan,
            trace: pipe("cloud_trace"),
            join: pipe("cloud_join"),
            pano: pipe("cloud_pano"),
            shade: pipe("cloud_shade_map"),
            maps: None,
            view: None,
        }
    }
    pub fn prepare(&mut self, gpu: &Gpu, sight: Option<[u32; 2]>) -> Result<()> {
        const U8: vk::Format = vk::Format::R8G8B8A8_UNORM;
        if self.maps.is_none() {
            let big = BIG[sight.is_some() as usize];
            self.maps = Some(Maps {
                big: gpu.image(&ImageDesc::d3("cloud noise", U8, big, big, big).storage())?,
                fine: gpu.image(&ImageDesc::d3("cloud detail", U8, FINE, FINE, FINE).storage())?,
                plan: gpu.image(&ImageDesc::d2("cloud plan", U8, PLAN, PLAN).storage())?,
                shade: gpu.image(&ImageDesc::d2("cloud shadow", F16, SHADE, SHADE).storage())?,
                pano: gpu.image(&ImageDesc::d2("cloud pano", F16, PANO[0], PANO[1]).storage())?,
                ready: false,
                bright: false,
                open: false,
            });
        }
        let Some(out) = sight else { return Ok(()) };
        if self.view.as_ref().is_some_and(|v| v.out == out) {
            return Ok(());
        }
        if let Some(v) = self.view.take() {
            let all = [v.rays, v.rays_info].into_iter().chain(v.join).chain(v.info);
            all.for_each(|i| gpu.destroy_image(i));
        }
        let half = out.map(|v| v.div_ceil(4).max(1));
        let size = half.map(|v| v * 2);
        let light = |n, s: [u32; 2]| gpu.image(&ImageDesc::d2(n, F16, s[0], s[1]).storage());
        let info = |n, s: [u32; 2]| gpu.image(&ImageDesc::d2(n, vk::Format::R16G16_SFLOAT, s[0], s[1]).storage());
        self.view = Some(Sight {
            out,
            size,
            rays: light("cloud rays", half)?,
            rays_info: info("cloud rays depth", half)?,
            join: [light("clouds a", size)?, light("clouds b", size)?],
            info: [info("clouds depth a", size)?, info("clouds depth b", size)?],
            fresh: true,
            open: [false; 2],
        });
        Ok(())
    }

    pub fn noise(&mut self, cmd: &Cmd, x: &Ctx) -> bool {
        let Some(m) = &mut self.maps else { return false };
        let new = !replace(&mut m.ready, true);
        if new {
            let run = |p: Pipe, i: &Image, size: [u32; 3], g: [u32; 3]| {
                cmd.storage(&[i]);
                cmd.dispatch(x.pl.get(p), &Noise { f: x.f, dst: i.rw[0], size }, g);
                cmd.sampled(&[i]);
            };
            run(self.big, &m.big, m.big.size, m.big.size.map(|n| n / 4));
            run(self.fine, &m.fine, [FINE; 3], [FINE / 4; 3]);
            run(self.plan, &m.plan, [PLAN, PLAN, 1], [PLAN / 8, PLAN / 8, 1]);
        }
        new
    }
    pub fn maps(&mut self, cmd: &Cmd, x: &Ctx) {
        let (all, a) = (self.noise(cmd, x), &x.v.air.gpu);
        let Some(m) = &mut self.maps else { return };
        let bright = !a.shades() && x.saves(CLOUDS_NONE);
        let open = clear(x);
        let run = |p: Pipe, i: &Image, size: [u32; 2], all: bool| {
            cmd.storage(&[i]);
            let q = Push { f: x.f, dst: [i.rw[0], 0], size, steps: all as u32, ..Zeroable::zeroed() };
            cmd.dispatch_px(x.pl.get(p), &q, size[0], size[1]);
            cmd.sampled(&[i]);
        };
        let (was_bright, was_open) = (replace(&mut m.bright, bright), replace(&mut m.open, open));
        if !(bright && was_bright) {
            run(self.shade, &m.shade, [SHADE; 2], all || bright);
        }
        if !(open && was_open) {
            run(self.pano, &m.pano, PANO, all || open);
        }
    }

    pub fn view(&mut self, cmd: &Cmd, x: &Ctx, fine: f32) {
        let Some(s) = &mut self.view else { return };
        let (cur, old) = (x.cur, x.old);
        if replace(&mut s.open[cur], clear(x)) && s.open[cur] {
            return;
        }
        let base = Push { f: x.f, depth: x.t.depth[cur].tex, ..Zeroable::zeroed() };
        let half = s.size.map(|v| v / 2);
        cmd.storage(&[&s.rays, &s.rays_info]);
        let q = Push {
            dst: [s.rays.rw[0], s.rays_info.rw[0]],
            size: half,
            steps: (64.0 * fine.clamp(0.4, 2.0)) as u32,
            ..base
        };
        cmd.dispatch_px(x.pl.get(self.trace), &q, half[0], half[1]);
        cmd.sampled(&[&s.rays, &s.rays_info, &s.join[old], &s.info[old]]);
        cmd.storage(&[&s.join[cur], &s.info[cur]]);
        let q = Push {
            dst: [s.join[cur].rw[0], s.info[cur].rw[0]],
            src: [s.rays.tex, s.rays_info.tex],
            hist: [s.join[old].tex, s.info[old].tex],
            steps: replace(&mut s.fresh, false) as u32,
            size: s.size,
            ..base
        };
        cmd.dispatch_px(x.pl.get(self.join), &q, s.size[0], s.size[1]);
        cmd.sampled(&[&s.join[cur], &s.info[cur]]);
    }
}
