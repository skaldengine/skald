//! Der Renderer von außen: anlegen, ein Bild rendern, es auslesen.
use crate::{
    View, WaterSet,
    frame::{Inner, Last, Method, Passes, Targets, Want},
    res::Resources,
};
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipelines, ShaderPaths, Swapchain, Use, gpu_location_readback, vk};
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Quality {
    /// Renderauflösung im Verhältnis zur Ausgabe
    pub scale: f32,
    /// false: vorberechnetes Umgebungslicht statt Raytracing für Indirektes und Spiegelungen
    pub gi: bool,
    /// Erlaubter Geometriefehler in Pixeln
    pub lod: f32,
    pub sharpen: f32,
    /// Verfahren, das aus der Renderauflösung die Ausgabe macht. Fehlt es, springt das eigene ein
    pub upscaler: Method,
    /// Zwischen je zwei gezeichneten Bildern ein errechnetes zeigen
    pub frame_generation: bool,
    /// Kurz vor knapp zeichnen, damit zwischen Eingabe und Bild nichts wartet
    pub low_latency: bool,
}
impl Default for Quality {
    fn default() -> Self {
        Self {
            scale: 0.67,
            gi: true,
            lod: 2.2,
            sharpen: 0.55,
            upscaler: Method::Skald,
            frame_generation: false,
            low_latency: true,
        }
    }
}

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    pub pipelines: Pipelines,
    pub res: Resources,
    pub quality: Quality,
    /// Für Messungen: 1 = ohne Filmkorn und mit fester Belichtung, 2 = zusätzlich ein Vergleichsbild ansammeln
    pub reference: u32,
    pub(crate) passes: Passes,
    pub(crate) t: Option<Targets>,
    /// Bilder für eine andere Renderauflösung, die gerade entstehen
    coming: Option<JoinHandle<Result<Inner>>>,
    /// Spuren im Schnee beim nächsten Bild vergessen
    pub trail_fresh: bool,
    pub blue_noise: u32,
    pub font: u32,
    /// Erste Textur-Nummer und Anzahl der Feuer-Volumen
    pub fire_tex: (u32, u32),
    _noise: Image,
    pub(crate) last: Last,
    /// Summe der Verschiebungen seit dem letzten Schnitt, siehe [`Self::shift`]
    pub(crate) origin: Vec3,
    /// Nummer des Bildes
    pub(crate) n: u64,
    pub stats_tris: u32,
    pub stats_clusters: u32,
    /// Was das nächste Bild vergisst, siehe [`Self::record`]
    pub(crate) reset_next: u32,
    /// Geladene Himmelsbilder: Name → Nummer, mittleres Licht
    pub skies: HashMap<String, (u32, [f32; 3])>,
}

impl Renderer {
    pub fn new(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<Self> {
        let mut pipelines = Pipelines::new(gpu, shaders)?;
        let passes = Passes::new(gpu, &mut pipelines)?;
        pipelines.refresh()?;
        Ok(Self {
            passes,
            res: Resources::new(gpu),
            quality: Default::default(),
            reference: 0,
            t: None,
            coming: None,
            trail_fresh: true,
            _noise: noise(gpu)?,
            blue_noise: 0,
            font: 0,
            fire_tex: (0, 0),
            last: Last::default(),
            origin: Vec3::ZERO,
            n: 0,
            stats_tris: 0,
            stats_clusters: 0,
            reset_next: 1,
            skies: HashMap::new(),
            pipelines,
            gpu: gpu.clone(),
        })
    }

    /// Ganzes Bild rendern. `swap` ist das Fensterbild oder `None` ohne Fenster.
    pub fn render(&mut self, v: &View, out: [u32; 2], swap: Option<&Swapchain>) -> Result<bool> {
        self.res.commit()?;
        self.passes.water.prepare(&self.gpu, &v.water)?;
        self.resize(out, self.passes.water.is_wet(), swap.is_some())?;
        // Im Fenster nur, wenn es zwei Bilder nacheinander zeigen kann
        self.generate(self.quality.frame_generation && swap.is_none_or(|s| s.shows_twice()))?;
        let mut cmd = self.gpu.begin()?;
        self.record(&mut cmd, v)?;
        self.n += 1;
        let Some(s) = swap else { return self.gpu.submit(cmd, None) };
        // Erst das errechnete Bild von davor, dann das gezeichnete
        let full = &self.t.as_ref().context("there are no render targets")?.full;
        let mid = full.between.as_ref().filter(|_| self.passes.framegen.made).map(|b| &b.mid);
        let mut shots = vec![];
        for img in mid.into_iter().chain([&full.ldr]) {
            let Some(shot) = s.acquire()? else {
                // Was schon geholt ist, gibt das neue Fenster zurück
                self.gpu.submit(cmd, None)?;
                return Ok(true);
            };
            show(&cmd, img, &s.images[shot.image as usize]);
            shots.push(shot);
        }
        self.gpu.submit(cmd, Some((s, &shots)))
    }

    /// Die Welt liegt ab jetzt um `by` verschoben. Alles, was sich der Renderer über Orte gemerkt hat, zieht mit um:
    /// Das nächste Bild schließt ohne Schnitt an.
    pub fn shift(&mut self, by: Vec3) {
        self.last.vp *= Mat4::from_translation(-by);
        self.last.inv = Mat4::from_translation(by) * self.last.inv;
        self.last.cam += by;
        self.origin += by;
        self.passes.shift(by);
        self.res.shift_skinned(by);
    }
    /// Diese Gewässer gelten bald, siehe `View::water`
    pub fn expect_water(&mut self, set: &Arc<WaterSet>) {
        self.passes.water.expect(&self.gpu, set);
    }
    /// Neue Szene mit einem Schnitt
    pub fn restart(&mut self) {
        self.origin = Vec3::ZERO;
        self.trail_fresh = true;
    }

    /// Zwischenbilder an Ausgabe, Renderauflösung und Wasser anpassen.
    /// `live`: Das Spiel läuft, eine neue Renderauflösung darf ein paar Bilder später kommen, statt dieses aufzuhalten.
    fn resize(&mut self, out: [u32; 2], wet: bool, live: bool) -> Result<()> {
        let want = |wet| Want::new(out, wet, self.quality.scale, self.quality.upscaler);
        let Some(t) = self.t.as_mut().filter(|t| t.out == out) else {
            self.gpu.wait_idle();
            self.t.take().into_iter().for_each(|t| t.free(&self.gpu));
            self.reset_next = 1;
            self.t = Some(Targets::new(&self.gpu, want(wet))?);
            return Ok(());
        };
        if let Some(job) = self.coming.take_if(|j| !live || j.is_finished()) {
            let new = job.join().map_err(|_| anyhow::anyhow!("changing the resolution crashed"))??;
            if new.fits(want(wet)) {
                t.swap(&self.gpu, new);
                self.reset_next = if self.reset_next == 1 { 1 } else { 2 };
            } else {
                new.free(&self.gpu);
            }
        }
        // Einmal nass, bleibt der Platz dafür: Die nächste Szene hat meist auch Wasser
        let want = want(wet || t.water.is_some());
        if t.fits(want) || self.coming.is_some() {
            return Ok(());
        }
        if live {
            let gpu = self.gpu.clone();
            self.coming = Some(std::thread::spawn(move || Inner::new(&gpu, want)));
        } else {
            t.swap(&self.gpu, Inner::new(&self.gpu, want)?);
            self.reset_next = if self.reset_next == 1 { 1 } else { 2 };
        }
        Ok(())
    }

    /// Letztes Bild als RGBA8 lesen.
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        self.read(&self.t.as_ref().context("no frame has been rendered yet")?.full.ldr)
    }
    pub(crate) fn read(&self, img: &Image) -> Result<(u32, u32, Vec<u8>)> {
        let size = img.w() as u64 * img.h() as u64 * 4;
        let b = self.gpu.buffer("capture", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(img, &b);
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let mut d = b.read()[..size as usize].to_vec();
        d.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        self.gpu.destroy_buffer(b);
        Ok((img.w(), img.h(), d))
    }
    pub fn render_size(&self) -> [u32; 2] {
        self.t.as_ref().map_or([0; 2], |t| t.res)
    }
}

/// Fertiges Bild in das Fenster kopieren
fn show(cmd: &Cmd, from: &Image, window: &Image) {
    cmd.discard(window);
    cmd.blit(from, window);
    cmd.using(window, Use::Present);
}
/// Zufallswürfel für `vnoise` in noise.slang, das ihn als Bild 0 erwartet
fn noise(gpu: &Gpu) -> Result<Image> {
    let noise = gpu.image(&ImageDesc::d3("noise", vk::Format::R16_UNORM, 64, 64, 64))?;
    let mut x = 0x2545_f491u32;
    let cells: Vec<u8> = (0..64 * 64 * 64)
        .flat_map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            ((x >> 8) as u16).to_le_bytes()
        })
        .collect();
    gpu.fill_image(&noise, &cells, &[0])?;
    gpu.fixed_image(&noise, 0);
    Ok(noise)
}
