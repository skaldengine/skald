use crate::{
    Overlay, Part, Quality, Rare, Renderer, Sheet, View,
    frame::{
        Effects, Passes,
        flat::{Flat, Set},
        ui::{Font, alone},
    },
    own::{ShaderFile, Shelf, Worn},
    show,
    workshop::{Made, Workshop, make},
};
use anyhow::{Context, Result};
use skald_asset::Texture;
use skald_gpu::{Gpu, Image, Menus, Pipelines, Swapchain};
use std::{
    ops::{Deref, DerefMut},
    path::PathBuf,
    sync::Arc,
    thread::JoinHandle,
    time::Duration,
};

const FOR_GAMES: [(&str, &str); 1] = [("geometry.slang", "own_gather")];

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Side {
    pub own: Vec<ShaderFile>,
    pub worn: Option<Worn>,
    pub flat: bool,
    pub both: bool,
    pub beside: bool,
    pub land: bool,
    pub rare: Rare,
    pub quality: Quality,
}

#[derive(Default)]
pub(crate) struct Solid(Option<Box<Passes>>);
impl Solid {
    pub(crate) fn is_there(&self) -> bool {
        self.0.is_some()
    }
    pub(crate) fn there(&self) -> Option<&Passes> {
        self.0.as_deref()
    }
}
impl Deref for Solid {
    type Target = Passes;
    #[inline]
    fn deref(&self) -> &Passes {
        self.0.as_ref().expect("the 3D side of the renderer has not been started")
    }
}
impl DerefMut for Solid {
    #[inline]
    fn deref_mut(&mut self) -> &mut Passes {
        self.0.as_mut().expect("the 3D side of the renderer has not been started")
    }
}

pub(crate) fn solid(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Passes> {
    gpu.draws_3d()?;
    skald_gpu::slow("The 3D side of the renderer", || Passes::new(gpu, pl, gpu.draws_with_rays()))
}
pub(crate) fn effects(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Effects> {
    let light = !gpu.draws_with_rays();
    pl.resting(|_| light, |pl| Effects::new(gpu, pl, light))
}

impl Renderer {
    pub fn ready_3d(&mut self) -> Result<()> {
        self.hurry();
        self.receive(Duration::MAX)?;
        if self.passes.0.is_none() {
            let p = solid(&self.gpu, &mut self.pipelines)?;
            if self.effects.is_none() {
                self.effects = Some(effects(&self.gpu, &mut self.pipelines)?);
            }
            self.pipelines.refresh()?;
            self.set_3d(p);
        }
        Ok(())
    }
    pub fn shader_files(&mut self) -> Result<Vec<PathBuf>> {
        if self.is_3d() && !self.gpu.draws_with_rays() {
            Passes::enlist(&self.gpu, &mut self.pipelines)?;
        }
        self.pipelines.files()
    }
    pub fn every_shader(&mut self) -> Result<Vec<PathBuf>> {
        self.enlist_all()?;
        self.shader_files()
    }
    pub(crate) fn enlist_all(&mut self) -> Result<()> {
        self.ready_2d()?;
        self.ready_3d()?;
        for (file, entry) in FOR_GAMES {
            self.pipelines.compute(file, entry);
        }
        Ok(())
    }
    pub(crate) fn one_more(&mut self) -> Result<Solid> {
        let p = solid(&self.gpu, &mut self.pipelines)?;
        self.pipelines.refresh()?;
        Ok(Solid(Some(Box::new(p))))
    }
    pub(crate) fn set_3d(&mut self, p: Passes) {
        self.upscalers = p.upscale.list(&self.gpu);
        self.passes.0 = Some(Box::new(p));
    }
    pub fn begin(&mut self, pl: &mut Pipelines, side: &Side, lenient: bool) -> Result<()> {
        self.worn = side.worn.clone();
        self.take_shaders(Some(&mut *pl), &side.own, lenient)?;
        if side.flat {
            let mut f = Flat::new(&self.gpu, pl)?;
            pl.refresh()?;
            f.paint.effects(pl)?;
            self.flat = Some(Box::new(f));
        }
        let both = side.both && self.gpu.draws_3d().is_ok();
        if side.flat && both && side.beside {
            self.workshop = Some(Workshop::open(&self.gpu, pl, side)?);
        } else if !side.flat || both {
            let Made { passes, effects, .. } = make(&self.gpu, pl, side)?;
            self.effects = Some(effects);
            self.set_3d(passes);
        }
        if !side.flat && side.both {
            let mut f = Flat::new(&self.gpu, pl)?;
            f.paint.enlist(pl)?;
            self.flat = Some(Box::new(f));
        }
        Ok(())
    }
    pub fn ready_2d(&mut self) -> Result<()> {
        if self.flat.is_none() {
            let mut f = Flat::new(&self.gpu, &mut self.pipelines)?;
            self.pipelines.refresh()?;
            f.paint.effects(&mut self.pipelines)?;
            self.flat = Some(Box::new(f));
            self.share_art();
        }
        Ok(())
    }
    fn take_shaders(&mut self, pl: Option<&mut Pipelines>, own: &[ShaderFile], lenient: bool) -> Result<()> {
        let mut shelf = Shelf::load(own);
        let old = self.res.own.shelf.clone();
        if *old == shelf {
            return Ok(());
        }
        let running = pl.is_none() && self.is_3d();
        let pl = pl.unwrap_or(&mut self.pipelines);
        if !skald_files::finished() {
            shelf.sift(pl.paths());
        }
        if !lenient {
            shelf.newly(&old)?;
        }
        if *old == shelf {
            return Ok(());
        }
        let before = pl.set_own(shelf.own_for(self.worn.as_ref(), pl.paths())?);
        if running {
            self.renew_own(before)?;
        }
        self.res.set_shaders(shelf);
        Ok(())
    }
    pub fn ready_for(&mut self, own: Vec<ShaderFile>, flat: bool, lenient: bool) -> Result<()> {
        self.take_shaders(None, &own, lenient)?;
        if !flat {
            return self.ready_3d();
        }
        self.ready_2d()?;
        let mut all = self.flat.iter_mut().chain(&mut self.aside.flat);
        all.try_for_each(|f| f.paint.effects(&mut self.pipelines))
    }
    pub fn set_font(&mut self, t: &Texture) -> Result<()> {
        self.font = self.res.texture("font", t)?;
        if self.gpu.menus() == Menus::Painted {
            let s = Sheet::empty([t.size[0], t.size[1]], 1);
            s.put([0, 0, t.size[0], t.size[1]], &t.data[..(t.size[0] * t.size[1]) as usize]);
            self.letters = Some(Arc::new(s));
        }
        Ok(())
    }
    pub fn is_3d(&self) -> bool {
        self.passes.0.is_some()
    }
    pub(crate) fn render_flat(
        &mut self,
        views: &[View],
        parts: &[Part],
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        self.ready_2d()?;
        if self.is_3d() {
            self.pipelines.tend();
        }
        if let Some(t) = self.t.take() {
            self.gpu.wait_idle();
            t.free(&self.gpu);
            if let Some(Ok(Ok(new))) = self.coming.take().map(JoinHandle::join) {
                new.free(&self.gpu);
            }
        }
        self.hdr = swap.and_then(|s| s.hdr);
        let Some(f) = &mut self.flat else { return Ok(false) };
        let mut cmd = self.gpu.begin()?;
        let ui = views.first().map_or(0, |v| alone(&cmd, &self.res, v));
        let set = Set {
            font: Font { tex: self.font, px: self.letters.as_deref() },
            ui,
            n: self.n,
            look: &self.look,
            hdr: self.hdr,
        };
        f.record(&mut cmd, &mut self.pipelines, (views, parts), out, &set)?;
        let ldr = f.picture().context("there are no render targets")?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, ldr)?;
        }
        self.n += 1;
        self.clock += 1;
        self.filled = false;
        let Some(s) = swap else { return self.gpu.submit(cmd, None) };
        let last = top.as_ref().and_then(|t| t.shown()).unwrap_or(ldr);
        let Some(shot) = s.acquire()? else {
            self.gpu.submit(cmd, None)?;
            return Ok(true);
        };
        show(&cmd, last, &s.images[shot.image as usize]);
        self.gpu.submit(cmd, Some((s, &[shot])))
    }
    pub fn picture(&self) -> Option<&Image> {
        match &self.t {
            Some(t) => self.split.whole.as_ref().or(Some(&t.full.ldr)),
            None => self.flat.as_ref().and_then(|f| f.picture()),
        }
    }
    pub fn render_size(&self) -> [u32; 2] {
        match &self.t {
            Some(t) => t.res,
            None => self.flat.as_ref().map_or([0; 2], |f| f.size()),
        }
    }
    pub fn lamp_counts(&self) -> [u32; 3] {
        let l = self.passes.0.as_ref().map(|p| &p.lamps.now);
        l.map_or([0; 3], |l| [l.on, l.count, l.shown])
    }
    pub fn snap(&mut self, flat: bool) {
        match &mut self.flat {
            Some(f) if flat => f.snap.ask(),
            _ => self.passes.0.iter_mut().for_each(|p| p.snap.ask()),
        }
    }
    pub fn snapped(&mut self) -> Option<Vec<u8>> {
        let flat = self.flat.as_mut().and_then(|f| f.snap.take(self.n));
        flat.or_else(|| self.passes.0.as_mut().and_then(|p| p.snap.take(self.n)))
    }
}
