//! Laufendes Spiel samt Renderer. Grundlage für Fenster, Dev-Modus, Einzelbilder und Tests.
use crate::boot::{self, Slots};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_core::{assets::Assets, audio::Audio, input::Input, script::Game, ui::Text};
use skald_gpu::{Gpu, Swapchain};
use skald_render::{Renderer, Stamp};
use std::{path::Path, sync::Arc, time::Instant};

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
}
impl Engine {
    /// Shader, Texturen und Modelle laden. Läuft auf einem eigenen Thread, während das Fenster den Ladebalken zeigt.
    pub fn load(gpu: &Arc<Gpu>, root: &Path, game: &str) -> Result<(Assets, Renderer)> {
        let t = Instant::now();
        let mut a = Assets::open(root, game)?;
        let models = a.all_models()?;
        a.ready(&models)?;
        let mut r = boot::renderer(gpu, root)?;
        log::info!("{} shaders ready after {:.1} s", r.pipelines.count(), t.elapsed().as_secs_f32());
        a.upload(&mut r, &models)?;
        let (used, total) = gpu.memory();
        log::info!("Loaded after {:.1} s, graphics memory {} of {} MB", t.elapsed().as_secs_f32(), used >> 20, total >> 20);
        Ok((a, r))
    }
    pub fn new(gpu: Arc<Gpu>, a: Assets, r: Renderer, scene: Option<&str>, size: [u32; 2], store: serde_json::Map<String, serde_json::Value>) -> Result<Self> {
        let scene = scene.unwrap_or(&a.info.start).to_string();
        let game = Game::new(&a, &scene, store)?;
        Ok(Self { a, r, gpu, game, slots: Slots::default(), size, audio: None, backlog: vec![] })
    }
    pub fn headless(root: &Path, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<Self> {
        let gpu = boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let (a, r) = Self::load(&gpu, root, game)?;
        Self::new(gpu, a, r, scene, size, Default::default())
    }

    pub fn tick(&mut self, i: Input) -> Result<()> {
        self.game.tick(&self.a, i, self.size)?;
        let mut w = self.game.world.borrow_mut();
        match &mut self.audio {
            Some(a) => a.update(&mut w),
            None => w.audio.clear(),
        }
        Ok(())
    }
    /// Aktuellen Moment zeichnen. Rückgabe: Fenster muss neu angelegt werden.
    pub fn draw(&mut self, swap: Option<&Swapchain>, eye: &Eye) -> Result<bool> {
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
    pub fn replace(&mut self, g: Game) {
        self.game = g;
        self.slots.clear(&self.r);
        self.r.trail_fresh = true;
        self.backlog.clear();
        if let Some(a) = &mut self.audio {
            a.silence(0.2);
        }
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
        image::save_buffer(p, &rgb, self.w, self.h, image::ExtendedColorType::Rgb8).with_context(|| format!("could not write {}", p.display()))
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
                        let (o, q) = ((((cy * k + y) * self.w + cx * k + x) * 4) as usize, (((cy * k + y) * b.w + cx * k + x) * 4) as usize);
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
