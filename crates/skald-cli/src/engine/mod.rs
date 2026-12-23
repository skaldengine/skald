//! Laufendes Spiel samt Renderer. Grundlage für Fenster, Dev-Modus, Einzelbilder und Tests.
mod detail;
mod img;
mod marks;
pub mod measure;
mod picture;
mod prefs;
mod slots;
mod stock;
mod stream;
mod supply;

pub use img::Img;
pub use picture::Eye;
pub use prefs::Applied;
pub use slots::Slots;

use crate::boot;
use anyhow::Result;
use detail::Gaze;
use skald_core::files::Workspace;
use skald_core::{
    assets::{Assets, Needs},
    audio::Audio,
    input::Input,
    scene::SceneDesc,
    script::Game,
    settings::Desk,
    world::World,
};
use skald_gpu::{Gpu, LOAD};
use skald_render::{MaterialDesc, Renderer, Stamp};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use stock::Stock;

/// Alles, was vor dem ersten Bild fertig sein muss. Entsteht auf einem eigenen Thread.
pub struct Loaded {
    a: Assets,
    r: Renderer,
    world: World,
    stock: Stock,
    base: Needs,
}

impl Loaded {
    pub fn open_saves(&self, dir: &Path) {
        self.a.saves.open(dir);
    }
}

/// Ein Schritt von 1/60 s, in dem niemand etwas drückt
pub fn idle() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}

pub struct Engine {
    pub a: Assets,
    pub r: Renderer,
    pub gpu: Arc<Gpu>,
    pub game: Game,
    pub slots: Slots,
    pub size: [u32; 2],
    pub audio: Option<Audio>,
    /// Spuren im Schnee aus Schritten, die nicht gezeichnet wurden
    pub backlog: Vec<Stamp>,
    /// Szene, für die gerade alles auf der Karte liegt
    scene: String,
    pub stock: Stock,
    /// Was die Szene ohne ihre Zonen braucht
    base: Needs,
    /// Was die angekündigte Szene braucht, damit der Wechsel nicht rechnen muss
    ahead: Option<(String, Needs)>,
    /// Stand der Zonen und der Ankündigung, für den `stock` gerade sorgt
    key: (u64, bool),
    /// Seitdem wartet das Spiel auf seine neue Szene
    waiting: Option<Instant>,
    /// Zeitpunkt des letzten Einzelbilds, und welche Dinge da gerade in Bewegung waren
    pub moving: (f32, std::collections::BTreeSet<u32>),
    pub applied: Applied,
    /// Im Fenster läuft das Laden nebenher weiter, sonst wartet der Schritt darauf
    pub gentle: bool,
    /// Spielstand, dessen Bild gerade entsteht
    snapping: Option<String>,
    /// Ansicht und Bilder der 2D-Szene, die zuletzt gezeichnet wurde
    pub flat: Option<(skald_render::Camera, Box<skald_render::FlatView>)>,
}
impl Engine {
    /// Nur die Seite des Renderers starten, die diese Szene braucht. Die andere folgt, wenn das Spiel zu ihr wechselt
    fn ready(r: &mut Renderer, a: &Assets, scene: &str) -> Result<()> {
        r.ready_for(&a.game, &a.list("shaders", "slang"), SceneDesc::head(a, scene)?.is_flat())
    }
    /// Shader, Texturen und Modelle laden. Läuft auf einem eigenen Thread, während das Fenster den Ladebalken zeigt.
    pub fn load(
        gpu: &Arc<Gpu>,
        root: &Workspace,
        game: &str,
        scene: Option<&str>,
        size: [u32; 2],
        desk: Option<Desk>,
    ) -> Result<Loaded> {
        let t = Instant::now();
        let mut a = Assets::open(root, game)?;
        // Einstellungen, die das Fenster schon gelesen hat
        a.desk = desk.unwrap_or(a.desk);
        let models = a.all_models()?;
        a.ready(&models)?;
        let mut r = boot::renderer(gpu, root)?;
        let scene = scene.unwrap_or(&a.info.start).to_string();
        Self::ready(&mut r, &a, &scene)?;
        log::info!("{} shaders ready after {:.1} s", r.pipelines.count(), t.elapsed().as_secs_f32());
        a.upload_basics(&mut r, &models)?;
        let mut stock = Stock::new(gpu, &a)?;
        let base = a.needs(Some(&scene))?;
        stock.enter(base.clone(), Needs::default());
        let world = {
            let (a, scene) = (a.clone(), scene.clone());
            let job = std::thread::Builder::new().name("world".into()).stack_size(8 << 20);
            job.spawn(move || Game::world(&a, &scene))?
        };
        r.quality = a.desk.settings.quality();
        stock.share = r.quality.memory;
        stock.load_meshes(&mut r)?;
        let world = world.join().unwrap_or_else(|_| anyhow::bail!("building the world crashed"))?;
        let (mut need, next) = world.zone_needs();
        need.add(&base);
        stock.enter(need, next);
        let gaze = Gaze::new(&world.cam, size[1], r.quality.textures);
        stock.load_sets(&mut r, &world, &gaze)?;
        LOAD.begin(4, 1);
        let (used, total) = gpu.memory();
        log::info!(
            "Loaded after {:.1} s, graphics memory {} of {} MB",
            t.elapsed().as_secs_f32(),
            used >> 20,
            total >> 20
        );
        Ok(Loaded { a, r, world, stock, base })
    }
    pub fn new(
        gpu: Arc<Gpu>,
        Loaded { a, r, world, stock, base }: Loaded,
        size: [u32; 2],
        store: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self> {
        let game = Game::with(&a, world, store)?;
        Ok(Self::with(gpu, a, r, game, stock, base, size))
    }
    /// Kleine Engine für Vorschaubilder: nur diese eine Szene aus schon geöffneten Dateien
    #[cfg(feature = "dev")]
    pub fn studio(gpu: &Arc<Gpu>, root: &Workspace, mut a: Assets, scene: &str) -> Result<Loaded> {
        let mut r = boot::renderer(gpu, root)?;
        Self::ready(&mut r, &a, scene)?;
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
    /// Die Szene ohne ihr Skript, für den Editor
    #[cfg(feature = "dev")]
    pub fn still(gpu: Arc<Gpu>, Loaded { a, r, world, stock, base }: Loaded, size: [u32; 2]) -> Result<Self> {
        let game = Game::still(&a, world)?;
        Ok(Self::with(gpu, a, r, game, stock, base, size))
    }
    fn with(gpu: Arc<Gpu>, a: Assets, r: Renderer, game: Game, stock: Stock, base: Needs, size: [u32; 2]) -> Self {
        let scene = game.world.borrow().scene_name.clone();
        Self {
            a,
            r,
            gpu,
            game,
            slots: Slots::default(),
            size,
            audio: None,
            backlog: vec![],
            scene,
            stock,
            base,
            ahead: None,
            key: Default::default(),
            waiting: None,
            applied: Applied::default(),
            gentle: false,
            snapping: None,
            flat: None,
            moving: Default::default(),
        }
    }
    pub fn headless(root: &Workspace, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<Self> {
        let gpu = boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let l = Self::load(&gpu, root, game, scene, size, None)?;
        Self::new(gpu, l, size, Default::default())
    }

    pub fn tick(&mut self, i: Input) -> Result<()> {
        if self.waiting.is_some() {
            self.wait(Duration::from_millis(12))?;
            if self.waiting.is_some() {
                return Ok(());
            }
        }
        self.game.tick(&self.a, i, self.size)?;
        self.ticked()
    }
    /// Das Spiel ist einen Schritt weiter: neue Szene, Einstellungen und Klänge übernehmen
    pub fn ticked(&mut self) -> Result<()> {
        self.follow_scene()?;
        self.obey(false);
        let mut w = self.game.world.borrow_mut();
        match &mut self.audio {
            Some(a) => a.update(&mut w),
            None => w.audio.clear(),
        }
        Ok(())
    }
    /// Spiel austauschen, z. B. nach dem Neuladen eines Skripts.
    pub fn replace(&mut self, g: Game) -> Result<()> {
        self.exchange(g).map(drop)
    }
    /// Dasselbe, aber das bisherige Spiel bleibt am Leben
    pub fn exchange(&mut self, mut g: Game) -> Result<Game> {
        self.swap(&mut g).map(|_| g)
    }
    /// Dasselbe an Ort und Stelle
    pub fn swap(&mut self, g: &mut Game) -> Result<()> {
        self.a.upload_luts(&mut self.r)?;
        // Zurückspulen und Neuladen ändert nicht, was dieser Rechner kann
        g.world.borrow_mut().desk.machine = self.a.desk.machine.clone();
        std::mem::swap(&mut self.game, g);
        self.obey(false);
        self.waiting = None;
        self.slots.clear(&self.r);
        let base = self.a.needs(Some(&self.game.world.borrow().scene_name))?;
        self.renew_needs(base);
        let gentle = std::mem::take(&mut self.gentle);
        let r = self.follow_scene();
        self.gentle = gentle;
        self.r.trail_fresh = true;
        self.backlog.clear();
        if let Some(a) = &mut self.audio {
            a.silence(0.2);
        }
        r
    }
    /// Die Szene braucht jetzt anderes: Fehlendes kommt nebenher
    #[cfg(feature = "dev")]
    pub fn restock(&mut self) -> Result<()> {
        let need = self.a.needs(Some(&self.scene))?;
        self.renew_needs(need);
        Ok(())
    }
    /// Steht das Spiel, bis seine neue Szene geladen ist?
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }
    /// Neben dem Spiel laden statt davor: für das Fenster
    pub fn gently(&mut self) {
        self.gentle = true;
        self.stock.calm(true);
    }
    /// Andere Materialien benutzen und holen, was sie an Texturen brauchen.
    pub fn use_materials(&mut self, m: &[(String, MaterialDesc)]) -> Result<()> {
        for (n, d) in m {
            for l in d.every_layer() {
                anyhow::ensure!(self.a.cook.has_set(&l.set), "Material '{n}': texture set '{}' does not exist", l.set);
            }
        }
        self.r.res.set_materials(m)?;
        self.stock.set_materials(m);
        let mut need = self.a.needs_with(Some(&self.scene), m)?;
        for z in self.game.world.borrow().zones.iter().filter(|z| z.in_world()) {
            need.add(&self.a.needs_with(Some(&z.desc.scene), m)?);
        }
        self.renew_needs(need);
        self.stock.fill_missing(&mut self.r)?;
        self.r.res.commit()
    }
    pub fn timings(&self) -> Vec<(String, f32)> {
        self.gpu.timings.lock().iter().map(|(n, t)| (n.clone(), *t)).collect()
    }
    /// Zeit der Grafikkarte für das letzte Bild (ms)
    pub fn gpu_ms(&self) -> f32 {
        self.gpu.busy_ms()
    }
}
