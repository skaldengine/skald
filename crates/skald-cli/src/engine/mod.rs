//! Laufendes Spiel samt Renderer. Grundlage für Fenster, Dev-Modus, Einzelbilder und Tests.
mod diff;
mod img;
pub mod measure;
mod picture;
mod slots;
mod stream;

pub use img::Img;
pub use picture::Eye;
pub use slots::Slots;

use crate::boot;
use anyhow::Result;
use skald_core::{assets::Assets, audio::Audio, input::Input, script::Game};
use skald_gpu::Gpu;
use skald_render::{Renderer, Stamp};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use stream::Stream;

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
    stream: Option<Stream>,
    /// Im Fenster läuft das Laden nebenher weiter, sonst wartet der Schritt darauf
    pub gentle: bool,
}
impl Engine {
    /// Shader, Texturen und Modelle laden. Läuft auf einem eigenen Thread, während das Fenster den Ladebalken zeigt.
    pub fn load(gpu: &Arc<Gpu>, root: &Path, game: &str, scene: Option<&str>) -> Result<(Assets, Renderer)> {
        let t = Instant::now();
        let mut a = Assets::open(root, game)?;
        let models = a.all_models()?;
        a.ready(&models)?;
        let need = a.needs(Some(scene.unwrap_or(&a.info.start)))?;
        let mut r = boot::renderer(gpu, root)?;
        log::info!("{} shaders ready after {:.1} s", r.pipelines.count(), t.elapsed().as_secs_f32());
        a.upload(&mut r, &need)?;
        let (used, total) = gpu.memory();
        log::info!(
            "Loaded after {:.1} s, graphics memory {} of {} MB",
            t.elapsed().as_secs_f32(),
            used >> 20,
            total >> 20
        );
        Ok((a, r))
    }
    pub fn new(
        gpu: Arc<Gpu>,
        a: Assets,
        r: Renderer,
        scene: Option<&str>,
        size: [u32; 2],
        store: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Self> {
        let scene = scene.unwrap_or(&a.info.start).to_string();
        let game = Game::new(&a, &scene, store)?;
        let mut e = Self {
            a,
            r,
            gpu,
            game,
            slots: Slots::default(),
            size,
            audio: None,
            backlog: vec![],
            scene,
            stream: None,
            gentle: false,
        };
        e.follow_scene()?;
        Ok(e)
    }
    pub fn headless(root: &Path, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<Self> {
        let gpu = boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let (a, r) = Self::load(&gpu, root, game, scene)?;
        Self::new(gpu, a, r, scene, size, Default::default())
    }

    pub fn tick(&mut self, i: Input) -> Result<()> {
        if self.stream.is_some() {
            self.pump(Duration::from_millis(12))?;
            if self.stream.is_some() {
                return Ok(());
            }
        }
        self.game.tick(&self.a, i, self.size)?;
        self.follow_scene()?;
        let mut w = self.game.world.borrow_mut();
        match &mut self.audio {
            Some(a) => a.update(&mut w),
            None => w.audio.clear(),
        }
        Ok(())
    }
    /// Spiel austauschen, z. B. nach dem Neuladen eines Skripts.
    pub fn replace(&mut self, g: Game) -> Result<()> {
        self.game = g;
        self.stream = None;
        self.slots.clear(&self.r);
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
    pub fn timings(&self) -> Vec<(String, f32)> {
        self.gpu.timings.lock().iter().map(|(n, t)| (n.clone(), *t)).collect()
    }
    /// Zeit der Grafikkarte für das letzte Bild (ms)
    pub fn gpu_ms(&self) -> f32 {
        measure::total(&self.timings())
    }
}
