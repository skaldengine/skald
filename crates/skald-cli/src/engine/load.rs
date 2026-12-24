//! Alles laden, bevor das erste Bild entsteht: Shader, Welt, Modelle und Texturen nebeneinander.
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

/// Alles, was vor dem ersten Bild fertig sein muss. Entsteht auf einem eigenen Thread.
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
    /// Shader, Texturen und Modelle laden. Läuft auf einem eigenen Thread, während das Fenster den Ladebalken zeigt.
    /// `limit`: So lange werden Texturen noch verfeinert, wenn alles andere da ist. Der Rest kommt neben dem Spiel.
    pub fn load(gpu: &Arc<Gpu>, root: &Workspace, ahead: Ahead, size: [u32; 2], limit: Duration) -> Result<Loaded> {
        skald_work::begin(Clock::Wall);
        let (mut r, mut pipes) = {
            part!("renderer");
            let (mut r, mut pipes) = Renderer::bare(gpu, boot::shaders(root))?;
            match ahead.side() {
                Some(side) => r.begin(&mut pipes, &side, ahead.lenient)?,
                None => return ahead.found().and_then(|_| bail!("the first scene could not be read")),
            }
            (r, pipes)
        };
        // Die Shader brauchen nichts vom Spiel und das Spiel nichts von ihnen, erst das erste Bild braucht beide
        let shaders = aside("shaders", move || {
            let t = Instant::now();
            pipes.refresh()?;
            log::info!("{} shaders ready after {:.1} s", pipes.count(), t.elapsed().as_secs_f32());
            Ok(pipes)
        })?;
        let rest = Self::stock_up(gpu, &mut r, ahead, size, limit, &|| !shaders.is_finished());
        LOAD.begin(4, 1);
        // Fehlt etwas, gehen die Shader trotzdem zu Ende: Sie benutzen die Karte
        r.pipelines = {
            part!("shaders");
            wait(shaders)?
        };
        let (a, world, stock, base) = rest?;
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
    /// Alles außer den Shadern. `busy`: Sie sind noch nicht fertig, so lange kosten feinere Texturen keine Zeit
    fn stock_up(
        gpu: &Arc<Gpu>,
        r: &mut Renderer,
        ahead: Ahead,
        size: [u32; 2],
        limit: Duration,
        busy: &dyn Fn() -> bool,
    ) -> Result<(Assets, World, Stock, Needs)> {
        let lenient = ahead.lenient;
        let Found { mut a, models, base, skies, world } = {
            part!("files");
            ahead.found()?
        };
        if lenient {
            // Beim Entwickeln wartet nur das erste Laden auf Fernsichten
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
            stock.load_first(r)?;
        }
        let world = {
            part!("world");
            wait(world)?
        };
        let (mut need, next) = world.zone_needs();
        need.add(&base);
        stock.enter(need, next);
        r.res.learn(stock.learn(&a))?;
        let gaze = Gaze::new(&world.cam, size[1], r.quality.textures);
        part!("textures");
        stock.load_sets(r, &world, &gaze, limit, busy)?;
        Ok((a, world, stock, base))
    }
    /// Kleine Engine für Vorschaubilder: nur diese eine Szene aus schon geöffneten Dateien
    #[cfg(feature = "dev")]
    pub fn studio(gpu: &Arc<Gpu>, root: &Workspace, mut a: Assets, scene: &str) -> Result<Loaded> {
        let mut r = boot::renderer(gpu, root)?;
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
