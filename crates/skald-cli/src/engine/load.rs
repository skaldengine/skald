//! Alles laden, bevor das erste Bild entsteht: Shader, Welt und Modelle nebeneinander, danach die Texturen für den
//! ersten Blick.
use super::{Engine, detail::Gaze, stock::Stock};
use crate::boot;
use anyhow::Result;
use skald_core::{
    assets::{Assets, Needs},
    files::Workspace,
    script::Game,
    settings::Desk,
    world::World,
};
use skald_gpu::{Gpu, LOAD};
use skald_render::Renderer;
use skald_work::{Clock, part};
use std::{
    path::Path,
    sync::Arc,
    thread::JoinHandle,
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

/// Etwas auf einem eigenen Thread anfangen
fn aside<T: Send + 'static>(
    name: &str,
    f: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<JoinHandle<Result<T>>> {
    Ok(std::thread::Builder::new().name(name.into()).stack_size(8 << 20).spawn(f)?)
}
fn wait<T>(h: JoinHandle<Result<T>>) -> Result<T> {
    let name = h.thread().name().unwrap_or_default().to_string();
    h.join().unwrap_or_else(|_| anyhow::bail!("loading crashed ({name})"))
}

impl Engine {
    /// Shader, Texturen und Modelle laden. Läuft auf einem eigenen Thread, während das Fenster den Ladebalken zeigt.
    /// `limit`: So lange werden Texturen verfeinert, der Rest kommt neben dem Spiel.
    pub fn load(
        gpu: &Arc<Gpu>,
        root: &Workspace,
        game: &str,
        scene: Option<&str>,
        size: [u32; 2],
        desk: Option<Desk>,
        limit: Duration,
    ) -> Result<Loaded> {
        skald_work::begin(Clock::Wall);
        let files = skald_work::enter("files");
        let mut a = Assets::open(root, game)?;
        // Einstellungen, die das Fenster schon gelesen hat
        a.desk = desk.unwrap_or(a.desk);
        let models = a.all_models()?;
        // Die Shader brauchen nichts vom Spiel und das Spiel nichts von ihnen
        let shaders = {
            let (gpu, root) = (gpu.clone(), root.clone());
            aside("shaders", move || {
                let t = Instant::now();
                let r = boot::renderer(&gpu, &root)?;
                log::info!("{} shaders ready after {:.1} s", r.pipelines.count(), t.elapsed().as_secs_f32());
                Ok(r)
            })?
        };
        let scene = scene.unwrap_or(&a.info.start).to_string();
        let skies = {
            let a = a.clone();
            aside("skies", move || a.read_skies(|_| true))?
        };
        // Fehlt etwas, gehen die Shader trotzdem zu Ende: Sie benutzen die Karte
        let world = a.ready(&models).and_then(|_| a.load_infos(&models)).and_then(|_| {
            let (a, scene) = (a.clone(), scene.clone());
            aside("world", move || Game::world(&a, &scene))
        });
        let stock = Stock::new(gpu, &a).and_then(|mut s| {
            let base = a.needs(Some(&scene))?;
            s.enter(base.clone(), Needs::default());
            s.load_ahead();
            Ok((s, base))
        });
        drop(files);
        let mut r = {
            part!("shaders");
            wait(shaders)?
        };
        let world = world?;
        {
            part!("basics");
            a.upload_basics(&mut r, &models, wait(skies)?)?;
        }
        let (mut stock, base) = stock?;
        r.quality = a.desk.settings.quality();
        stock.share = r.quality.memory;
        {
            part!("models");
            stock.load_first(&mut r)?;
        }
        let world = {
            part!("world");
            wait(world)?
        };
        let (mut need, next) = world.zone_needs();
        need.add(&base);
        stock.enter(need, next);
        let gaze = Gaze::new(&world.cam, size[1], r.quality.textures);
        {
            part!("textures");
            stock.load_sets(&mut r, &world, &gaze, limit)?;
        }
        LOAD.begin(4, 1);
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
    /// Kleine Engine für Vorschaubilder: nur diese eine Szene aus schon geöffneten Dateien
    #[cfg(feature = "dev")]
    pub fn studio(gpu: &Arc<Gpu>, root: &Workspace, mut a: Assets, scene: &str) -> Result<Loaded> {
        let mut r = boot::renderer(gpu, root)?;
        let models = a.needs(Some(scene))?.models;
        a.load_infos(&models)?;
        a.upload_tables(&mut r)?;
        r.res.partial = true;
        r.res.set_materials(&a.materials()?)?;
        let mut stock = Stock::new(gpu, &a)?;
        let base = a.needs(Some(scene))?;
        stock.enter(base.clone(), Needs::default());
        let world = Game::world(&a, scene)?;
        Ok(Loaded { a, r, world, stock, base })
    }
}
