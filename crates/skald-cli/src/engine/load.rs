use super::{
    Engine,
    ahead::{Ahead, Found, aside, wait},
    detail::Gaze,
    stock::Stock,
};
use crate::boot;
use anyhow::{Result, bail};
use skald_core::{
    assets::{Assets, Far, Needs},
    files::Workspace,
    world::World,
};
use skald_gpu::{Gpu, LOAD};
use skald_render::Renderer;
use skald_work::{Clock, part};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

pub(super) const USUAL: Duration = Duration::from_secs(3);

pub struct Loaded {
    pub(super) a: Assets,
    pub(super) r: Renderer,
    pub(super) world: World,
    pub(super) stock: Stock,
    pub(super) base: Needs,
}

impl Loaded {
    pub fn open_saves(&self, dir: &Path) {
        self.a.saves.open(dir);
    }
}

impl Engine {
    pub fn load(gpu: &Arc<Gpu>, root: &Workspace, ahead: Ahead, size: [u32; 2], limit: Duration) -> Result<Loaded> {
        skald_work::begin(Clock::Wall);
        let (mut r, mut pipes, flat) = {
            part!("renderer");
            let (mut r, mut pipes) = Renderer::bare(gpu, boot::shaders_on(gpu, root))?;
            let Some(side) = ahead.side() else {
                return ahead.found().and_then(|_| bail!("the first scene could not be read"));
            };
            r.begin(&mut pipes, &side, ahead.lenient)?;
            (r, pipes, side.flat)
        };
        let shaders = aside("shaders", move || {
            let t = Instant::now();
            pipes.refresh()?;
            log::info!("{} shaders ready after {:.1} s", pipes.count(), t.elapsed().as_secs_f32());
            Ok(pipes)
        })?;
        let rest = Self::stock_up((gpu, &mut r), ahead, flat, size, limit, &|| !shaders.is_finished());
        LOAD.begin(4, 1);
        r.pipelines = {
            part!("shaders");
            wait(shaders)?
        };
        let (a, world, stock, base) = rest?;
        if r.is_coming() && !LOAD.first() {
            part!("3D side");
            r.receive(USUAL)?;
        }
        let took = skald_work::end();
        let parts: Vec<_> =
            took.iter().filter(|p| p.depth == 1).map(|p| format!("{} {:.1}", p.name, p.ms / 1e3)).collect();
        let (used, total) = gpu.memory();
        log::info!(
            "Loaded after {:.1} s ({}), graphics memory {} of {} MB",
            took[0].ms / 1e3,
            parts.join(", "),
            used >> 20,
            total >> 20
        );
        Ok(Loaded { a, r, world, stock, base })
    }
    fn stock_up(
        (gpu, r): (&Arc<Gpu>, &mut Renderer),
        ahead: Ahead,
        flat: bool,
        size: [u32; 2],
        limit: Duration,
        busy: &dyn Fn() -> bool,
    ) -> Result<(Assets, World, Stock, Needs)> {
        let lenient = ahead.lenient;
        let Found { mut a, models, base, skies, world, start } = {
            part!("files");
            ahead.found()?
        };
        if lenient {
            a.far = Far::Later;
        }
        let mut stock = Stock::new(gpu, &a)?;
        stock.hurry(limit);
        stock.enter(base.clone(), Needs::default());
        stock.load_ahead();
        {
            part!("basics");
            a.upload_basics(r, &models, wait(skies)?)?;
        }
        r.quality = a.desk.settings.quality();
        stock.share = r.quality.memory;
        {
            part!("models");
            stock.load_first(r, flat)?;
        }
        let world = {
            part!("world");
            wait(world)?
        };
        drop(start);
        r.quality = world.desk.settings.quality();
        a.upload_example(r, &world.scene_name)?;
        let (mut need, next) = world.zone_needs();
        need.add(&base);
        stock.enter(need, next);
        r.res.learn(stock.learn(&a))?;
        let gaze = Gaze::new(&world.cam, size[1], r.quality.textures);
        part!("textures");
        stock.load_sets(r, &world, &gaze, limit, busy)?;
        Ok((a, world, stock, base))
    }
    #[cfg(feature = "dev")]
    pub fn studio(gpu: &Arc<Gpu>, root: &Workspace, mut a: Assets, scene: &str) -> Result<Loaded> {
        let mut r = boot::renderer(gpu, root)?;
        let _start = a.cook.start();
        r.ready_for(a.shaders(), skald_core::scene::SceneDesc::head(&a, scene)?.is_flat(), true)?;
        let models = a.needs(Some(scene))?.models;
        a.load_infos(&models)?;
        a.upload_tables(&mut r)?;
        r.res.partial = true;
        r.res.set_materials(&a.materials()?)?;
        let mut stock = Stock::new(gpu, &a)?;
        let base = a.needs(Some(scene))?;
        stock.enter(base.clone(), Needs::default());
        let world = skald_core::script::Game::world(&a, scene)?;
        Ok(Loaded { a, r, world, stock, base })
    }
}
