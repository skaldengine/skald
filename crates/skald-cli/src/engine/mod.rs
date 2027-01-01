mod ahead;
mod aside;
mod beside;
mod detail;
mod img;
mod lacking;
mod land;
mod load;
mod marks;
pub mod measure;
mod picture;
mod prefs;
mod ripen;
mod side;
mod slots;
mod soon;
pub mod steady;
mod stock;
mod stop;
mod stream;
mod supply;
mod thrift;
mod wear;

pub use ahead::Ahead;
#[cfg(feature = "dev")]
pub use beside::Beside;
pub use img::Img;
pub use load::Loaded;
pub use picture::Eye;
pub use prefs::Applied;
pub use slots::Slots;

use crate::boot;
use anyhow::Result;
use aside::Aside;
use skald_core::files::Workspace;
use skald_core::{
    assets::{Assets, Needs},
    audio::Audio,
    input::Input,
    save::Saves,
    script::Game,
};
use skald_gpu::Gpu;
#[cfg(feature = "dev")]
use skald_render::MaterialDesc;
use skald_render::{Renderer, Stamp};
use skald_work::{Lent, part};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use stock::Stock;

pub fn idle() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}

pub struct Engine {
    pub a: Assets,
    cells: skald_render::CellAnswers,
    pub r: Lent<Renderer>,
    pub aside: Aside,
    pub gpu: Arc<Gpu>,
    pub game: Game,
    pub slots: Slots,
    pub size: [u32; 2],
    pub audio: Option<Audio>,
    pub backlog: Vec<Stamp>,
    scene: String,
    brought: Vec<String>,
    changes: u32,
    pub stock: Stock,
    base: Needs,
    ahead: Option<(String, Vec<String>, Needs)>,
    key: (u64, u8, Option<String>),
    flood: Option<Arc<skald_render::WaterSet>>,
    waiting: Option<Instant>,
    pub moving: (f64, std::collections::BTreeSet<u32>),
    pub applied: Applied,
    pub gentle: bool,
    fresh: bool,
    young: bool,
    leap: bool,
    pub rests: bool,
    snapping: Option<(String, Arc<Saves>)>,
    pub flat: aside::Shown,
    pub eye: Eye,
    pub second: beside::Second,
    land: Option<land::Ground>,
    wearing: wear::Wearing,
    #[cfg(feature = "dev")]
    held: Option<skald_core::script::debug::Held>,
}
impl Engine {
    pub fn new(
        gpu: Arc<Gpu>,
        Loaded { a, r, world, stock, base }: Loaded,
        size: [u32; 2],
        store: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self> {
        let game = Game::with(&a, world, store)?;
        Ok(Self::with(gpu, a, r, game, stock, base, size))
    }
    #[cfg(feature = "dev")]
    pub fn still(gpu: Arc<Gpu>, Loaded { a, r, world, stock, base }: Loaded, size: [u32; 2]) -> Result<Self> {
        let game = Game::still(&a, world)?;
        Ok(Self::with(gpu, a, r, game, stock, base, size))
    }
    fn with(gpu: Arc<Gpu>, a: Assets, r: Renderer, game: Game, stock: Stock, base: Needs, size: [u32; 2]) -> Self {
        let (scene, brought, changes) = {
            let w = game.world.borrow();
            (w.scene_name.clone(), w.scene.brought.clone(), game.changes)
        };
        Self {
            a,
            cells: r.cells.clone(),
            r: Lent::new(r),
            aside: Aside::default(),
            gpu,
            game,
            slots: Slots::default(),
            size,
            audio: None,
            backlog: vec![],
            scene,
            brought,
            changes,
            stock,
            base,
            ahead: None,
            key: Default::default(),
            waiting: None,
            flood: None,
            applied: Applied::default(),
            gentle: false,
            fresh: false,
            young: false,
            leap: false,
            rests: false,
            snapping: None,
            flat: None,
            eye: Eye::default(),
            second: Default::default(),
            land: None,
            wearing: Default::default(),
            #[cfg(feature = "dev")]
            held: None,
            moving: Default::default(),
        }
    }
    pub fn headless(root: &Workspace, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<Self> {
        let gpu = boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let l = Self::load(&gpu, root, Ahead::new(root, game, scene, None)?, size, Duration::MAX)?;
        Self::new(gpu, l, size, Default::default())
    }

    pub fn tick(&mut self, i: Input) -> Result<()> {
        let Some(i) = self.ready(i)? else { return Ok(()) };
        self.game.tick(&self.a, i, self.size)?;
        self.ticked()
    }
    fn ready(&mut self, mut i: Input) -> Result<Option<Input>> {
        self.rests = false;
        if self.waiting.is_some() {
            self.wait(Duration::from_millis(12))?;
            if self.waiting.is_some() {
                self.game.rest();
                return Ok(None);
            }
        }
        if i.cells.is_none() {
            i.cells = self.heard();
        }
        Ok(Some(i))
    }
    fn heard(&self) -> skald_core::input::Cells {
        let all = std::mem::take(&mut *self.cells.lock().unwrap_or_else(|e| e.into_inner()));
        if all.is_empty() { None } else { self.game.world.borrow().steps.news(all) }
    }
    pub fn ticked(&mut self) -> Result<()> {
        {
            part!("scene");
            self.obey(false);
            self.follow_scene()?;
            self.follow_soon();
        }
        part!("sound");
        let mut w = self.game.world.borrow_mut();
        match &mut self.audio {
            Some(a) => a.update(&mut w),
            None => w.audio.clear(),
        }
        Ok(())
    }
    pub fn replace(&mut self, g: Game) -> Result<()> {
        self.exchange(g).map(drop)
    }
    pub fn exchange(&mut self, mut g: Game) -> Result<Game> {
        self.swap(&mut g).map(|_| g)
    }
    pub fn swap(&mut self, g: &mut Game) -> Result<()> {
        self.release();
        self.rests = false;
        self.a.upload_luts(&mut self.r)?;
        g.world.borrow_mut().desk.machine = self.a.desk.machine.clone();
        std::mem::swap(&mut self.game, g);
        self.obey(false);
        self.waiting = None;
        self.slots.clear(&self.r);
        let (scene, more) = {
            let w = self.game.world.borrow();
            (w.scene_name.clone(), w.scene.brought.clone())
        };
        let base = self.a.needs_for(&scene, &more)?;
        self.a.load_infos(&base.models)?;
        self.a.upload_example(&mut self.r, &scene)?;
        self.renew_needs(base);
        let gentle = std::mem::take(&mut self.gentle);
        let r = self.follow_scene();
        self.gentle = gentle;
        self.young = false;
        self.r.trail_fresh = true;
        self.backlog.clear();
        if let Some(a) = &mut self.audio {
            a.silence(0.2);
        }
        r
    }
    #[cfg(feature = "dev")]
    pub fn restock(&mut self) -> Result<()> {
        let need = self.a.needs_for(&self.scene, &self.brought)?;
        self.renew_needs(need);
        Ok(())
    }
    #[cfg(feature = "dev")]
    pub fn renew_shaders(&mut self) -> Result<()> {
        self.renew_with(self.a.shaders())
    }
    #[cfg(feature = "dev")]
    pub fn look_ahead(&mut self, files: bool) -> Result<()> {
        let mats = self.a.materials()?;
        let worn = self.worn_now();
        self.r.look_ahead(&self.a.shaders(), &mats, worn, files)
    }
    #[cfg(feature = "dev")]
    fn renew_with(&mut self, own: Vec<skald_render::ShaderFile>) -> Result<()> {
        let flat = self.game.world.borrow().is_flat();
        self.r.ready_for(own, flat, false)?;
        self.r.pipelines.refresh()?;
        self.game.world.borrow_mut().know_shaders(&self.a)
    }
    pub fn arriving(&self) -> bool {
        self.stock.arriving()
    }
    pub fn land_count(&self) -> Option<serde_json::Value> {
        self.land.as_ref().map(|l| l.count())
    }
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }
    pub fn gently(&mut self) {
        self.gentle(true);
    }
    pub fn gentle(&mut self, on: bool) -> bool {
        self.stock.calm(on);
        std::mem::replace(&mut self.gentle, on)
    }
    #[cfg(feature = "dev")]
    pub fn use_materials(&mut self, m: &[(String, MaterialDesc)]) -> Result<()> {
        let shelf = self.a.shelf_for(m);
        for (n, d) in m {
            for s in d.every_set(&shelf) {
                anyhow::ensure!(self.a.cook.has_set(s), "Material '{n}': texture set '{s}' does not exist");
            }
        }
        self.r.res.set_materials(m)?;
        self.stock.set_materials(m, &shelf);
        let mut need = self.a.needs_with(&self.scene, &self.brought, m)?;
        for z in self.game.world.borrow().zones.iter().filter(|z| z.in_world()) {
            need.add(&self.a.needs_with(&z.desc.scene, &[], m)?);
        }
        self.a.load_infos(&need.models)?;
        self.suits(&need)?;
        self.renew_needs(need);
        self.stock.fill_missing(&mut self.r)?;
        if !self.r.res.own.shelf.suits(m) {
            self.renew_with(self.a.shaders().into_iter().map(|f| f.worn(m)).collect())?;
        }
        self.r.res.commit()
    }
    pub fn timings(&self) -> Vec<(String, f32)> {
        self.gpu.timings.lock().iter().map(|(n, t)| (n.clone(), *t)).collect()
    }
    pub fn gpu_ms(&self) -> f32 {
        self.gpu.busy_ms()
    }
}
