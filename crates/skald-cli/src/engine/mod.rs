//! Laufendes Spiel samt Renderer. Grundlage für Fenster, Dev-Modus, Einzelbilder und Tests.
mod ahead;
mod aside;
mod beside;
mod detail;
mod img;
mod land;
mod load;
mod marks;
pub mod measure;
mod picture;
mod prefs;
mod ripen;
mod slots;
mod stock;
mod stream;
mod supply;
mod thrift;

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

/// Ein Schritt von 1/60 s, in dem niemand etwas drückt
pub fn idle() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}

pub struct Engine {
    pub a: Assets,
    /// Zellen, nach denen ein Skript gefragt hat. Der Renderer legt sie hier ab
    cells: skald_render::CellAnswers,
    /// Zeichnet manchmal nebenher, siehe `aside.rs`. Wer ihn anfasst, wartet darauf
    pub r: Lent<Renderer>,
    pub aside: Aside,
    pub gpu: Arc<Gpu>,
    pub game: Game,
    pub slots: Slots,
    pub size: [u32; 2],
    pub audio: Option<Audio>,
    /// Spuren im Schnee aus Schritten, die nicht gezeichnet wurden
    pub backlog: Vec<Stamp>,
    /// Szene, für die gerade alles auf der Karte liegt, und nach dem wievielten Wechsel des Spiels
    scene: String,
    changes: u32,
    pub stock: Stock,
    /// Was die Szene ohne ihre Zonen braucht
    base: Needs,
    /// Was die angekündigte Szene braucht, damit der Wechsel nicht rechnen muss
    ahead: Option<(String, Needs)>,
    /// Stand der Zonen, der Ankündigung und die angekündigte Szene, für die `stock` gerade sorgt
    key: (u64, u8, Option<String>),
    /// Das Wasser, das der Renderer zuletzt gemeldet bekam
    flood: Option<Arc<skald_render::WaterSet>>,
    /// Seitdem wartet das Spiel auf seine neue Szene
    waiting: Option<Instant>,
    /// Zeitpunkt des letzten Einzelbilds, und welche Dinge da gerade in Bewegung waren
    pub moving: (f64, std::collections::BTreeSet<u32>),
    pub applied: Applied,
    /// Im Fenster läuft das Laden nebenher weiter, sonst wartet der Schritt darauf
    pub gentle: bool,
    /// Die Szene hat gerade begonnen: Das erste Bild wartet auf seine Geometrie
    fresh: bool,
    /// Spielstand, dessen Bild gerade entsteht
    snapping: Option<String>,
    /// Ansicht und Bilder der 2D-Szene, die zuletzt gezeichnet wurde
    pub flat: aside::Shown,
    pub second: beside::Second,
    /// Kacheln und Pflanzen der Landschaft, nur in einer Szene mit `land`
    land: Option<land::Ground>,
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
    /// Die Szene ohne ihr Skript, für den Editor
    #[cfg(feature = "dev")]
    pub fn still(gpu: Arc<Gpu>, Loaded { a, r, world, stock, base }: Loaded, size: [u32; 2]) -> Result<Self> {
        let game = Game::still(&a, world)?;
        Ok(Self::with(gpu, a, r, game, stock, base, size))
    }
    fn with(gpu: Arc<Gpu>, a: Assets, r: Renderer, game: Game, stock: Stock, base: Needs, size: [u32; 2]) -> Self {
        let (scene, changes) = (game.world.borrow().scene_name.clone(), game.changes);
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
            snapping: None,
            flat: None,
            second: Default::default(),
            land: None,
            moving: Default::default(),
        }
    }
    pub fn headless(root: &Workspace, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<Self> {
        let gpu = boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let l = Self::load(&gpu, root, Ahead::new(root, game, scene, None)?, size, Duration::MAX)?;
        Self::new(gpu, l, size, Default::default())
    }

    pub fn tick(&mut self, mut i: Input) -> Result<()> {
        if self.waiting.is_some() {
            self.wait(Duration::from_millis(12))?;
            if self.waiting.is_some() {
                return Ok(());
            }
        }
        // Aus einer Aufzeichnung kommen sie mit
        if i.cells.is_none() {
            i.cells = self.heard();
        }
        self.game.tick(&self.a, i, self.size)?;
        self.ticked()
    }
    /// Was die Karte über die Zellen sagt, nach denen das Spiel gefragt hat, soweit es neu ist
    fn heard(&self) -> skald_core::input::Cells {
        let all = std::mem::take(&mut *self.cells.lock().unwrap_or_else(|e| e.into_inner()));
        if all.is_empty() { None } else { self.game.world.borrow().steps.news(all) }
    }
    /// Das Spiel ist einen Schritt weiter: neue Szene, Einstellungen und Klänge übernehmen
    pub fn ticked(&mut self) -> Result<()> {
        {
            part!("scene");
            self.follow_scene()?;
            self.obey(false);
        }
        part!("sound");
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
        self.a.load_infos(&base.models)?;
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
    /// Geänderte Shader des Spiels einsetzen. Taugen sie nichts, bleiben die alten
    #[cfg(feature = "dev")]
    pub fn renew_shaders(&mut self) -> Result<()> {
        let flat = self.game.world.borrow().is_flat();
        self.r.ready_for(self.a.shaders(), flat, false)?;
        self.r.pipelines.refresh()?;
        self.game.world.borrow_mut().know_shaders(&self.a)
    }
    /// Werden gerade noch Texturen oder Modelle nachgeladen?
    pub fn arriving(&self) -> bool {
        self.stock.arriving()
    }
    /// Was die Landschaft auf der Karte belegt
    pub fn land_count(&self) -> Option<serde_json::Value> {
        self.land.as_ref().map(|l| l.count())
    }
    /// Steht das Spiel, bis seine neue Szene geladen ist?
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }
    /// Neben dem Spiel laden statt davor: für das Fenster
    pub fn gently(&mut self) {
        self.gentle(true);
    }
    /// Rückgabe: wie es vorher war
    pub fn gentle(&mut self, on: bool) -> bool {
        self.stock.calm(on);
        std::mem::replace(&mut self.gentle, on)
    }
    /// Andere Materialien benutzen und holen, was sie an Texturen brauchen.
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
        let mut need = self.a.needs_with(Some(&self.scene), m)?;
        for z in self.game.world.borrow().zones.iter().filter(|z| z.in_world()) {
            need.add(&self.a.needs_with(Some(&z.desc.scene), m)?);
        }
        self.renew_needs(need);
        self.stock.fill_missing(&mut self.r)?;
        if !self.r.res.own.shelf.suits(m) {
            self.renew_shaders()?;
        }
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
