mod raster;
mod rays;

use super::{Common, Ctx, Effects, Lists, Method, Passes, Portraits, Task, figures, post::Taste, prepare::Ready};
use crate::{Quality, Renderer, Resources, ScreenAt, View};
use anyhow::{Context, Result};
use skald_gpu::{Cmd, Gpu};
use std::collections::HashMap;

struct With<'a> {
    gpu: &'a Gpu,
    res: &'a mut Resources,
    fx: &'a mut Effects,
    portraits: &'a mut Portraits,
    quality: &'a Quality,
    skins: &'a figures::Skins,
    lists: &'a Lists,
    task: &'a Task,
    now: u64,
    n: u64,
    live: bool,
    more: bool,
}
struct End<'a> {
    method: Method,
    taste: Taste<'a>,
    luts: &'a HashMap<String, (u32, u64)>,
    font: super::ui::Font<'a>,
}

impl Renderer {
    pub(super) fn draw(&mut self, cmd: &mut Cmd, v: &View, r: &Ready) -> Result<()> {
        let more = self.is_more(v);
        let x = Ctx {
            v,
            t: self.t.as_ref().context("there are no render targets")?,
            pl: &self.pipelines,
            f: r.f,
            cur: r.cur,
            old: 1 - r.cur,
            eye: &r.eye,
            last: &self.last,
            reset: r.reset,
            expo: self.passes.post.develop.expo.addr,
            crowd: self.quality.particles,
            skin: r.skin,
            tests: r.tests,
            looks: r.looks,
        };
        let mut w = With {
            gpu: &self.gpu,
            res: &mut self.res,
            fx: self.effects.as_mut().context("there are no particles without the 3D side")?,
            portraits: &mut self.portraits,
            quality: &self.quality,
            skins: &r.skins,
            lists: &r.lists,
            task: &r.task,
            now: r.now,
            n: self.n,
            live: self.live,
            more,
        };
        let end = End {
            method: Method::of(&self.upscaling.name),
            taste: Taste { q: &self.quality, l: &self.look, hdr: self.hdr, n: self.n },
            luts: &self.luts,
            font: super::ui::Font { tex: self.font, px: self.letters.as_deref() },
        };
        let visible = self.passes.visible().map_or(0, |b| b.addr);
        let Passes { common, rays, raster } = &mut *self.passes;
        if let Some(raster) = raster {
            raster.draw(cmd, &x, common, &mut w)?;
        } else {
            common.compute.record(cmd, &x, r.now, self.measuring)?;
            common.below(cmd, &x, &w);
            self.trail_fresh = false;
            rays.as_mut().context("there is no way to draw a 3D scene")?.draw(cmd, &x, common, &mut w)?;
            common.above(cmd, &x, &mut w, visible)?;
        }
        common.finish(cmd, &x, &end, visible)
    }
}

impl Common {
    fn below(&mut self, cmd: &mut Cmd, x: &Ctx, w: &With) {
        cmd.scope("tracks+sky", |cmd| {
            self.tracks.record(cmd, x);
            self.weather.before(cmd, x);
            self.sky.record(cmd, x);
            cmd.sampled(&[&self.sky.img, &self.tracks.img]);
            self.weather.ambient(cmd, x);
        });
        cmd.scope("characters", |cmd| self.figures.record(cmd, x, w.res, w.skins));
        self.water.tend(cmd, x);
    }

    fn above(&mut self, cmd: &mut Cmd, x: &Ctx, w: &mut With, visible: u64) -> Result<()> {
        self.cards.record(cmd, x, &self.fog, w.now)?;
        self.screens.record(cmd, x, ScreenAt::Solid, visible)?;
        self.glass.prepare(cmd, x, &self.fog);
        w.fx.record(cmd, x, &self.water, (&w.res.meshes, w.quality.smoke, w.live))?;
        self.volumes.record(cmd, x, &w.res.volumes)?;
        self.weather.stars(cmd, x);
        self.water.record(cmd, x, &self.fog, &self.glass)?;
        let fx = &*w.fx;
        let smoke = (&self.volumes, fx, &self.compute);
        self.particles.behind(cmd, x, (&self.water, &self.fog, &self.glass, &self.weather), smoke);
        self.haze.record(cmd, x, fx, &self.glass, true)?;
        self.glass.record(cmd, x, &self.fog, self.water.is_wet());
        self.particles.record(cmd, x, (&self.water, &self.fog, &self.glass, &self.weather), smoke);
        self.motes.record(cmd, x, &self.fog);
        self.haze.record(cmd, x, fx, &self.glass, false)?;
        self.screens.record(cmd, x, ScreenAt::Before, visible)
    }

    fn finish(&mut self, cmd: &mut Cmd, x: &Ctx, end: &End, visible: u64) -> Result<()> {
        self.upscale.record(cmd, x, end.method);
        let rest = cmd.scope("post", |cmd| {
            let rest = self.post.record(cmd, x, &end.taste, end.luts);
            self.screens.record(cmd, x, ScreenAt::After, visible)?;
            self.snap.record(cmd, &x.t.full.ldr, end.taste.n)?;
            anyhow::Ok(rest)
        })?;
        let mid = self.framegen.record(cmd, x);
        cmd.scope("ui", |cmd| {
            self.ui.renew(cmd, x.v)?;
            for img in std::iter::once(&x.t.full.ldr).chain(mid) {
                self.ui.record(cmd, x, end.font, img)?;
                rest.into_iter().for_each(|look| self.post.display(cmd, x, look, img));
            }
            anyhow::Ok(())
        })?;
        #[cfg(feature = "editor")]
        self.editor.record(cmd, x, super::things(x.v), visible, x.eye.vp_clean, end.taste.n);
        Ok(())
    }
}
