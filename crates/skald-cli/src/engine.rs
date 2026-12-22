//! Laufendes Spiel samt Renderer. Grundlage für Fenster, Dev-Modus, Einzelbilder und Tests.
use crate::boot::{self, Slots};
use anyhow::{Context, Result};
use glam::Vec3;
use rayon::prelude::*;
use skald_asset::{Mesh, Texture};
use skald_core::{
    assets::{Assets, Load, Needs},
    audio::Audio,
    input::Input,
    script::Game,
    ui::Text,
};
use skald_gpu::{Gpu, Swapchain};
use skald_render::{Renderer, Stamp, View};
use std::{
    path::Path,
    sync::{
        Arc,
        mpsc::{Receiver, sync_channel},
    },
    time::{Duration, Instant},
};

pub struct Img {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

/// Andere Ansicht für eine Aufnahme, ohne die Kamera des Spiels anzufassen.
#[derive(Clone, Copy, Default, Debug)]
pub struct Eye {
    pub pos: Option<Vec3>,
    pub target: Option<Vec3>,
    pub fov: Option<f32>,
    pub debug: u32,
}
impl Eye {
    pub fn free(&self) -> bool {
        self.pos.is_some() || self.target.is_some() || self.fov.is_some()
    }
}

enum Piece {
    Set(String, Box<[Texture; 3]>),
    Mesh(String, Box<Mesh>),
}
/// Nachschub für die nächste Szene: andere Threads lesen, jedes Bild wandert ein Teil auf die Karte
struct Stream {
    rx: Receiver<Result<Piece>>,
    done: usize,
    total: usize,
    begin: Instant,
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

    /// Hat die Szene gewechselt und lädt das Spiel szenenweise: Altes entladen, Fehlendes holen.
    fn follow_scene(&mut self) -> Result<()> {
        let now = self.game.world.borrow().scene_name.clone();
        if now == self.scene {
            return Ok(());
        }
        self.scene = now;
        if self.a.info.load != Load::Scene {
            return Ok(());
        }
        let need = self.a.needs(Some(&self.scene))?;
        self.gpu.wait_idle();
        self.slots = Slots::default();
        self.r.res.drop_skinned();
        self.a.evict(&mut self.r, &need);
        let Needs { models, sets } = need;
        let sets: Vec<_> = sets.into_iter().filter(|s| !self.r.res.sets.contains_key(s)).collect();
        let models: Vec<_> = models.into_iter().filter(|m| !self.r.res.mesh_ids.contains_key(m)).collect();
        let (tx, rx) = sync_channel(4);
        self.stream = Some(Stream { rx, done: 0, total: sets.len() + models.len(), begin: Instant::now() });
        let cook = self.a.cook.clone();
        std::thread::Builder::new().name("nachladen".into()).spawn(move || {
            let send = |p: Result<Piece>| tx.send(p).ok();
            sets.par_iter().try_for_each(|n| send(cook.set(n).map(|t| Piece::Set(n.clone(), Box::new(t)))))?;
            models.par_iter().try_for_each(|n| send(cook.mesh(n).map(|m| Piece::Mesh(n.clone(), Box::new(m)))))
        })?;
        if !self.gentle {
            self.pump(Duration::MAX)?;
        }
        Ok(())
    }
    /// Nachschub auf die Karte bringen, höchstens so lange.
    fn pump(&mut self, limit: Duration) -> Result<()> {
        let t = Instant::now();
        while let Some(s) = &mut self.stream {
            if s.done == s.total {
                let begin = s.begin;
                self.stream = None;
                self.r.res.set_materials(&self.a.materials()?)?;
                self.r.res.commit()?;
                self.game.world.borrow_mut().cut = true;
                self.r.trail_fresh = true;
                let (used, total) = self.gpu.memory();
                log::info!(
                    "Scene '{}' loaded after {:.1} s, graphics memory {} of {} MB",
                    self.scene,
                    begin.elapsed().as_secs_f32(),
                    used >> 20,
                    total >> 20
                );
                break;
            }
            let Some(rest) = limit.checked_sub(t.elapsed()) else { break };
            match if limit == Duration::MAX { s.rx.recv().ok() } else { s.rx.recv_timeout(rest).ok() } {
                Some(p) => {
                    match p? {
                        Piece::Set(n, t) => self.r.res.set(&n, &t)?,
                        Piece::Mesh(n, m) => {
                            self.r.res.mesh(&n, &m)?;
                        }
                    }
                    s.done += 1;
                }
                None if limit == Duration::MAX => anyhow::bail!("Loading the scene '{}' stopped halfway", self.scene),
                None => break,
            }
        }
        Ok(())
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
    /// Aktuellen Moment zeichnen. Rückgabe: Fenster muss neu angelegt werden.
    pub fn draw(&mut self, swap: Option<&Swapchain>, eye: &Eye) -> Result<bool> {
        if let Some(s) = &self.stream {
            // Schwarzbild mit einem schmalen Balken, die alte Szene gibt es nicht mehr
            let mut w = self.game.world.borrow_mut();
            let (k, x) = (s.done as f32 / s.total.max(1) as f32, w.ui.width / 2.0 - 160.0);
            let show = (s.begin.elapsed().as_secs_f32() - 0.6).clamp(0.0, 1.0);
            let old = std::mem::take(&mut w.ui.items);
            w.ui.rect(x, 1000.0, 320.0, 2.0, [0.5, 0.5, 0.5, 0.25 * show], 1.0, 0.0);
            w.ui.rect(x, 1000.0, (320.0 * k).max(2.0), 2.0, [0.93, 0.85, 0.7, 0.9 * show], 1.0, 0.0);
            let v = View {
                fade: 0.0,
                cut: true,
                dt: 1.0 / 60.0,
                ui: std::mem::replace(&mut w.ui.items, old),
                ..Default::default()
            };
            return self.r.render(&v, self.size, swap);
        }
        let w = self.game.world.borrow();
        self.slots.update(&w, &mut self.r)?;
        let mut v = w.view(&self.r.res.mesh_ids, &self.slots.map);
        drop(w);
        v.cam.pos = eye.pos.unwrap_or(v.cam.pos);
        v.cam.target = eye.target.unwrap_or(v.cam.target);
        v.cam.fov = eye.fov.unwrap_or(v.cam.fov);
        if eye.free() {
            v.cam.aperture = 0.0;
            v.cam.see_through = 0.0;
            // Freie Ansichten zeigen die Szene auch, wenn das Spiel gerade abgeblendet hat
            v.fade = 1.0;
            v.cam.roll = 0.0;
        }
        v.debug = eye.debug;
        let n = self.backlog.len().min(64);
        v.stamps.extend(self.backlog.drain(..n));
        self.r.render(&v, self.size, swap)
    }
    /// Denselben Moment mehrfach zeichnen, bis Licht und Kanten ruhig sind.
    pub fn settle(&mut self, eye: &Eye, frames: u32, cut: bool) -> Result<Img> {
        let old = self.game.world.borrow().cut;
        for i in 0..frames.max(1) {
            self.game.world.borrow_mut().cut = cut && i == 0;
            self.draw(None, eye)?;
            // Nur beim ersten Mal bewegt: danach steht die Szene
            for s in &mut self.r.res.skinned {
                s.prev.clone_from(&s.bones);
            }
            let mut w = self.game.world.borrow_mut();
            w.stamps.clear();
            for e in &mut w.entities {
                e.prev = e.xform();
            }
        }
        self.game.world.borrow_mut().cut = old;
        self.capture()
    }
    pub fn capture(&self) -> Result<Img> {
        self.gpu.wait_submitted()?;
        let (w, h, px) = self.r.capture()?;
        Ok(Img { w, h, px })
    }
    /// Beschriftung unten links ins nächste Bild.
    pub fn label(&self, t: &str) {
        let mut w = self.game.world.borrow_mut();
        let k = w.ui.font.width(t, 34.0, 1.0);
        w.ui.rect(20.0, 1000.0, k + 40.0, 60.0, [0.0, 0.0, 0.0, 0.7], 10.0, 0.0);
        w.ui.text(40.0, 1043.0, t, Text { size: 34.0, spacing: 1.0, ..Default::default() });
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
}

impl Img {
    pub fn save(&self, p: &Path) -> Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let rgb: Vec<u8> = self.px.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
        image::save_buffer(p, &rgb, self.w, self.h, image::ExtendedColorType::Rgb8)
            .with_context(|| format!("could not write {}", p.display()))
    }
    pub fn load(p: &Path) -> Result<Self> {
        let i = image::open(p).with_context(|| format!("{}", p.display()))?.to_rgba8();
        Ok(Self { w: i.width(), h: i.height(), px: i.into_raw() })
    }
    /// Verkleinern um einen ganzen Faktor, gemittelt.
    pub fn half(&self, k: u32) -> Self {
        let k = k.max(1);
        let (w, h) = (self.w / k, self.h / k);
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 4];
                for j in 0..k {
                    for i in 0..k {
                        let o = (((y * k + j) * self.w + x * k + i) * 4) as usize;
                        (0..4).for_each(|c| s[c] += self.px[o + c] as u32);
                    }
                }
                px.extend(s.map(|v| (v / (k * k)) as u8));
            }
        }
        Self { w, h, px }
    }
    /// Mehrere Bilder als Raster mit `cols` Spalten.
    pub fn sheet(v: &[Img], cols: u32) -> Self {
        let (w, h, g) = (v[0].w, v[0].h, 6);
        let cols = cols.min(v.len() as u32).max(1);
        let rows = (v.len() as u32).div_ceil(cols);
        let (fw, fh) = (cols * w + (cols - 1) * g, rows * h + (rows - 1) * g);
        let mut px = [16u8, 16, 18, 255].repeat((fw * fh) as usize);
        for (k, i) in v.iter().enumerate() {
            let (x, y) = (k as u32 % cols * (w + g), k as u32 / cols * (h + g));
            for r in 0..h.min(i.h) {
                let (d, s) = ((((y + r) * fw + x) * 4) as usize, (r * i.w * 4) as usize);
                let n = (w.min(i.w) * 4) as usize;
                px[d..d + n].copy_from_slice(&i.px[s..s + n]);
            }
        }
        Self { w: fw, h: fh, px }
    }
    /// Unterschied: Anteil geänderter Fläche (0..1), stärkste Stelle als Rechteck, Karte.
    pub fn diff(&self, b: &Img) -> (f32, Option<[u32; 4]>, Img) {
        let (w, h) = (self.w.min(b.w), self.h.min(b.h));
        let k = 8;
        let (cw, ch) = (w / k, h / k);
        let mut map = self.px.clone();
        let (mut n, mut bx) = (0u32, [u32::MAX, u32::MAX, 0, 0]);
        for cy in 0..ch {
            for cx in 0..cw {
                // Mittel über 8×8 Punkte, damit Bildrauschen nicht zählt
                let mut d = [0i32; 3];
                for y in 0..k {
                    for x in 0..k {
                        let (o, q) = (
                            (((cy * k + y) * self.w + cx * k + x) * 4) as usize,
                            (((cy * k + y) * b.w + cx * k + x) * 4) as usize,
                        );
                        (0..3).for_each(|c| d[c] += b.px[q + c] as i32 - self.px[o + c] as i32);
                    }
                }
                let v = d.iter().map(|v| v.abs()).max().unwrap() as f32 / (k * k) as f32;
                let hit = v > 5.0;
                if hit {
                    n += 1;
                    bx = [bx[0].min(cx * k), bx[1].min(cy * k), bx[2].max((cx + 1) * k), bx[3].max((cy + 1) * k)];
                }
                let t = (v / 48.0).min(1.0);
                for y in 0..k {
                    for x in 0..k {
                        let o = (((cy * k + y) * self.w + cx * k + x) * 4) as usize;
                        let g = (map[o] as f32 * 0.3 + map[o + 1] as f32 * 0.6 + map[o + 2] as f32 * 0.1) * 0.35;
                        let c = if hit { [g + 255.0 * t.sqrt(), g + 150.0 * t, g] } else { [g, g, g] };
                        (0..3).for_each(|i| map[o + i] = c[i].min(255.0) as u8);
                    }
                }
            }
        }
        (n as f32 / (cw * ch).max(1) as f32, (n > 0).then_some(bx), Img { w: self.w, h: self.h, px: map })
    }
}
