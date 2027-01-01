mod noise;
mod place;
mod size;

use crate::{
    Look, Overlay, Pictures, Quality, Sheet, Upscaler, Upscaling, View, WaterSet,
    fields::Fields,
    frame::{Counts, Effects, Inner, Last, Levels, Lists, Method, Portraits, Targets, Wish, flat::Flat},
    res::Resources,
    sides::Solid,
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_gpu::{Cmd, Gpu, HdrSpace, Image, Pipelines, ShaderPaths, Swapchain, Use};
use skald_work::part;
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    pub pipelines: Pipelines,
    pub res: Resources,
    pub quality: Quality,
    pub(crate) fields: Fields,
    pub(crate) portraits: Portraits,
    pub reference: u32,
    pub tests: u64,
    pub(crate) levels: Levels,
    pub look: Look,
    pub upscalers: Vec<Upscaler>,
    pub upscaling: Upscaling,
    pub(crate) hdr: Option<HdrSpace>,
    pub(crate) passes: Solid,
    pub(crate) workshop: Option<crate::workshop::Workshop>,
    pub(crate) ahead: Option<crate::ahead::Ahead>,
    pub(crate) effects: Option<Effects>,
    pub(crate) flat: Option<Box<Flat>>,
    pub(crate) t: Option<Targets>,
    pub(crate) coming: Option<JoinHandle<Result<Inner>>>,
    pub(crate) split: crate::split::Split,
    pub(crate) aside: crate::split::Aside,
    pub trail_fresh: bool,
    pub blue_noise: u32,
    pub font: u32,
    pub letters: Option<Arc<Sheet>>,
    pub fire_tex: Option<crate::VolumeTex>,
    _noise: Image,
    pub(crate) last: Last,
    pub(crate) lists: Lists,
    pub(crate) own: crate::own::Table,
    pub(crate) worn: Option<crate::Worn>,
    pub(crate) needed: crate::Rare,
    pub(crate) origin: Vec3,
    pub(crate) n: u64,
    pub(crate) clock: u64,
    pub stats: Counts,
    pub live: bool,
    pub gentle: bool,
    pub measuring: bool,
    pub counting: bool,
    pub filled: bool,
    pub contrast: Option<(u32, f32)>,
    pub cells: crate::CellAnswers,
    pub(crate) reset_next: u32,
    pub skies: HashMap<String, (u32, [f32; 3])>,
    pub pictures: Pictures,
    pub luts: HashMap<String, (u32, u64)>,
}

impl Renderer {
    pub fn new(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<Self> {
        let (mut r, pipelines) = Self::bare(gpu, shaders)?;
        r.pipelines = pipelines;
        Ok(r)
    }
    pub fn bare(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<(Self, Pipelines)> {
        let pipelines = Pipelines::new(gpu, shaders.clone())?;
        let r = Self {
            passes: Solid::default(),
            workshop: None,
            ahead: None,
            effects: None,
            flat: None,
            res: Resources::new(gpu)?,
            quality: Default::default(),
            fields: Fields::default(),
            portraits: Portraits::default(),
            reference: 0,
            tests: 0,
            levels: Levels::default(),
            look: Default::default(),
            upscalers: vec![],
            upscaling: Default::default(),
            hdr: None,
            t: None,
            coming: None,
            split: Default::default(),
            aside: Default::default(),
            trail_fresh: true,
            _noise: noise::cube(gpu)?,
            blue_noise: 0,
            font: 0,
            letters: None,
            fire_tex: None,
            last: Last::default(),
            lists: Lists::default(),
            own: Default::default(),
            worn: None,
            gentle: false,
            needed: Default::default(),
            origin: Vec3::ZERO,
            n: 0,
            clock: 0,
            stats: Counts::default(),
            live: false,
            measuring: false,
            counting: false,
            filled: false,
            contrast: None,
            cells: Default::default(),
            reset_next: 1,
            skies: HashMap::new(),
            pictures: HashMap::new(),
            luts: HashMap::new(),
            pipelines: Pipelines::none(gpu, shaders),
            gpu: gpu.clone(),
        };
        Ok((r, pipelines))
    }

    pub fn upscaler(&self) -> Method {
        if self.is_3d() { self.passes.upscale.last } else { Method::default() }
    }
    pub fn render(&mut self, v: &View, out: [u32; 2], swap: Option<&Swapchain>) -> Result<bool> {
        self.render_with(v, out, swap, None)
    }
    pub fn render_with(
        &mut self,
        v: &View,
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        if v.flat.is_some() {
            self.whole_again();
            return self.render_flat(std::slice::from_ref(v), &[], out, swap, top);
        }
        self.ready_3d()?;
        self.whole_again();
        self.hdr = swap.and_then(|s| s.hdr);
        let twice = self.upscaling.frames > 0 && top.is_none() && swap.is_none_or(|s| s.shows_twice());
        let mut cmd = self.compose(v, out, swap.is_some(), twice)?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, self.picture().context("there are no render targets")?)?;
        }
        self.n += 1;
        let stale = self.present(cmd, swap, top.as_deref())?;
        self.complete(1)?;
        Ok(stale)
    }
    pub(crate) fn compose(&mut self, v: &View, out: [u32; 2], live: bool, twice: bool) -> Result<Cmd> {
        if let Some(f) = &mut self.flat {
            f.rest();
        }
        let ready = skald_work::enter("prepare");
        self.res.commit()?;
        match &mut self.passes.raster {
            Some(r) => r.water.prepare(&self.gpu, &v.water)?,
            None => self.passes.water.prepare(&self.gpu, v)?,
        }
        let sight = self.passes.rays.is_some().then_some(out);
        self.passes.weather.prepare(&self.gpu, &v.air, sight)?;
        if let Some(r) = &mut self.passes.rays {
            r.contact.prepare(&self.gpu, &v.env)?;
        }
        let clear = self.res.any_clear(v);
        self.resize(out, [self.passes.water.is_wet(), clear], live)?;
        self.generate(twice)?;
        let wish = Wish { quality: self.quality, look: self.look, out };
        self.passes.fit(&self.gpu, v, &wish, self.n, live)?;
        if let (Some(t), Some(r)) = (&self.t, &mut self.passes.rays) {
            r.skin.prepare(&self.gpu, t, self.res.any_skin(), live)?;
        }
        drop(ready);
        let mut cmd = {
            part!("wait for the card");
            self.gpu.begin()?
        };
        part!("record");
        self.record(&mut cmd, v)?;
        self.aside.note(self.n);
        self.clock += 1;
        if std::mem::take(&mut self.passes.upscale.news) {
            self.upscalers = self.passes.upscale.list(&self.gpu);
        }
        Ok(cmd)
    }
    pub(crate) fn present(&self, cmd: Cmd, swap: Option<&Swapchain>, top: Option<&dyn Overlay>) -> Result<bool> {
        let Some(s) = swap else {
            part!("submit");
            return self.gpu.submit(cmd, None);
        };
        let full = &self.t.as_ref().context("there are no render targets")?.full;
        let made = self.passes.framegen.made && !self.is_split();
        let mid = full.between.as_ref().filter(|_| made).map(|b| &*b.mid);
        let mut shots = vec![];
        let last = top.and_then(|t| t.shown()).or(self.picture()).unwrap_or(&full.ldr);
        for img in mid.into_iter().chain([last]) {
            let Some(shot) = s.acquire()? else {
                self.gpu.submit(cmd, None)?;
                return Ok(true);
            };
            show(&cmd, img, &s.images[shot.image as usize]);
            shots.push(shot);
        }
        part!("submit");
        self.gpu.submit(cmd, Some((s, &shots)))
    }

    pub(crate) fn complete(&mut self, count: usize) -> Result<()> {
        if self.live {
            return Ok(());
        }
        self.gpu.wait_submitted()?;
        self.filled = false;
        for k in 0..count {
            self.exchange(k);
            let n = self.clock - (count - k) as u64;
            self.res.stream.answers(self.passes.answers(n), self.clock);
            let seen = self.passes.counts(n).copies;
            self.exchange(k);
            self.filled |= self.fields.cramped(seen);
            self.filled |= self.res.stream_all(self.clock)?;
        }
        Ok(())
    }

    pub fn expect_water(&mut self, set: &Arc<WaterSet>) {
        if !self.is_3d() || self.passes.raster.is_some() {
            return;
        }
        let mut first = true;
        self.each_pane(|r| {
            if std::mem::take(&mut first) || r.t.is_some() {
                r.passes.water.expect(&r.gpu, set);
            }
        });
    }
    #[cfg(feature = "editor")]
    pub fn picked(&mut self) -> Option<crate::Picked> {
        if self.is_3d() { self.passes.editor.answer.take() } else { None }
    }
    #[cfg(feature = "editor")]
    pub fn picking(&self) -> bool {
        self.is_3d() && self.passes.editor.busy()
    }
}

pub fn show(cmd: &Cmd, picture: &Image, window: &Image) {
    cmd.mark("window");
    cmd.discard(window);
    cmd.blit(picture, window);
    cmd.using(window, Use::Present);
}
impl Drop for Renderer {
    fn drop(&mut self) {
        self.leave();
        self.res.stream.finish();
    }
}
