//! Der Renderer von außen: anlegen, ein Bild rendern, es auslesen.
use crate::{
    Look, Overlay, Pictures, Quality, Upscaler, Upscaling, View, WaterSet,
    fields::Fields,
    frame::{Counts, Inner, Last, Method, Passes, Targets, Want, Wish},
    res::Resources,
};
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use skald_gpu::{
    Cmd, Gpu, HdrSpace, Image, ImageDesc, Pipelines, ShaderPaths, Swapchain, Use, gpu_location_readback, vk,
};
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    pub pipelines: Pipelines,
    pub res: Resources,
    pub quality: Quality,
    pub(crate) fields: Fields,
    /// Für Messungen: 1 = ohne Filmkorn und mit fester Belichtung, 2 = zusätzlich ein Vergleichsbild ansammeln
    pub reference: u32,
    /// Geschmack des Spielers
    pub look: Look,
    /// Alle Hochskalierer, auch die, die hier nicht gehen, und der gewählte
    pub upscalers: Vec<Upscaler>,
    pub upscaling: Upscaling,
    /// Farbraum des Bildschirms, `None` = gewöhnlich
    pub(crate) hdr: Option<HdrSpace>,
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
    /// Alle Bilder seit dem Start. Zählt nie zurück
    pub(crate) clock: u64,
    pub stats: Counts,
    /// Das Spiel läuft: Fehlende Geometrie kommt ein paar Bilder später. Sonst wartet das nächste Bild auf sie
    pub live: bool,
    /// Ohne `live`: Nach dem letzten Bild kam Geometrie dazu, das nächste sieht also anders aus
    pub filled: bool,
    /// Figur aus `View::probe` und um wie viele Blendenstufen sie heller ist als ihr Hintergrund
    pub contrast: Option<(u32, f32)>,
    /// Was das nächste Bild vergisst, siehe [`Self::record`]
    pub(crate) reset_next: u32,
    /// Geladene Himmelsbilder: Name → Nummer, mittleres Licht
    pub skies: HashMap<String, (u32, [f32; 3])>,
    /// Bilder und Profile für Lampen
    pub pictures: Pictures,
    /// Geladene Farbtabellen: Name → Nummer, Kennung des Inhalts
    pub luts: HashMap<String, (u32, u64)>,
}

impl Renderer {
    pub fn new(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<Self> {
        let mut pipelines = Pipelines::new(gpu, shaders)?;
        let passes = Passes::new(gpu, &mut pipelines)?;
        pipelines.refresh()?;
        let upscalers = passes.upscale.list(gpu);
        Ok(Self {
            passes,
            res: Resources::new(gpu)?,
            quality: Default::default(),
            fields: Fields::default(),
            reference: 0,
            look: Default::default(),
            upscalers,
            upscaling: Default::default(),
            hdr: None,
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
            clock: 0,
            stats: Counts::default(),
            live: false,
            filled: false,
            contrast: None,
            reset_next: 1,
            skies: HashMap::new(),
            pictures: HashMap::new(),
            luts: HashMap::new(),
            pipelines,
            gpu: gpu.clone(),
        })
    }

    /// Womit das letzte Bild hochskaliert wurde. Kann vom gewünschten abweichen, siehe `upscalers`
    pub fn upscaler(&self) -> Method {
        self.passes.upscale.last
    }
    /// Ganzes Bild rendern. `swap` ist das Fensterbild oder `None` ohne Fenster.
    pub fn render(&mut self, v: &View, out: [u32; 2], swap: Option<&Swapchain>) -> Result<bool> {
        self.render_with(v, out, swap, None)
    }
    /// Dasselbe, danach zeichnet `top` weiter
    pub fn render_with(
        &mut self,
        v: &View,
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        self.res.commit()?;
        self.passes.water.prepare(&self.gpu, v)?;
        self.hdr = swap.and_then(|s| s.hdr);
        self.passes.weather.prepare(&self.gpu, &v.air, out)?;
        self.passes.contact.prepare(&self.gpu, &v.env)?;
        self.resize(out, self.passes.water.is_wet(), swap.is_some())?;
        // Im Fenster nur, wenn es zwei Bilder nacheinander zeigen kann
        self.generate(self.upscaling.frames > 0 && top.is_none() && swap.is_none_or(|s| s.shows_twice()))?;
        let wish = Wish { quality: self.quality, look: self.look, out };
        self.passes.fit(&self.gpu, v, &wish, self.n, swap.is_some())?;
        if let Some(t) = &self.t {
            self.passes.skin.prepare(&self.gpu, t, self.res.any_skin(), swap.is_some())?;
        }
        let mut cmd = self.gpu.begin()?;
        self.record(&mut cmd, v)?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, &self.t.as_ref().context("there are no render targets")?.full.ldr)?;
        }
        self.n += 1;
        self.clock += 1;
        let stale = self.hand_over(cmd, swap, top.as_deref())?;
        if !self.live {
            self.complete()?;
        }
        Ok(stale)
    }

    /// Abschicken und zeigen. Rückgabe: Fenster muss neu angelegt werden.
    fn hand_over(&mut self, cmd: Cmd, swap: Option<&Swapchain>, top: Option<&dyn Overlay>) -> Result<bool> {
        if std::mem::take(&mut self.passes.upscale.news) {
            self.upscalers = self.passes.upscale.list(&self.gpu);
        }
        let Some(s) = swap else { return self.gpu.submit(cmd, None) };
        // Erst das errechnete Bild von davor, dann das gezeichnete
        let full = &self.t.as_ref().context("there are no render targets")?.full;
        let mid = full.between.as_ref().filter(|_| self.passes.framegen.made).map(|b| &b.mid);
        let mut shots = vec![];
        let last = top.and_then(|t| t.shown()).unwrap_or(&full.ldr);
        for img in mid.into_iter().chain([last]) {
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

    /// Alles holen, was das letzte Bild vermisst hat
    fn complete(&mut self) -> Result<()> {
        self.gpu.wait_submitted()?;
        self.res.stream.answers(self.passes.geometry.sieve.answers(self.clock - 1), self.clock);
        self.filled = self.res.stream_all(self.clock)?;
        Ok(())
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
        let (scale, method) = (self.quality.scale, Method::of(&self.upscaling.name));
        let (want, wide) = (|wet| Want::new(out, wet, scale, method), self.hdr.is_some());
        let Some(t) = self.t.as_mut().filter(|t| t.out == out && t.full.wide == wide) else {
            self.gpu.wait_idle();
            self.t.take().into_iter().for_each(|t| t.free(&self.gpu));
            self.reset_next = 1;
            self.t = Some(Targets::new(&self.gpu, want(wet), wide)?);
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

    /// Das nächste Bild klein und ohne Anzeigen aufheben, [`Self::snapped`] gibt es ein paar Bilder später heraus
    pub fn snap(&mut self) {
        self.passes.snap.ask();
    }
    /// RGBA in der Größe [`crate::SNAP`]
    pub fn snapped(&mut self) -> Option<Vec<u8>> {
        self.passes.snap.take(self.n)
    }
    /// Letztes Bild als RGBA8 lesen.
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        let t = self.t.as_ref().context("no frame has been rendered yet")?;
        if t.full.wide { self.read_wide(&t.full.ldr) } else { self.read(&t.full.ldr) }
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
    /// Antwort auf `EditView::pick`, einmal abzuholen
    #[cfg(feature = "editor")]
    pub fn picked(&mut self) -> Option<crate::Picked> {
        self.passes.editor.answer.take()
    }
    /// Steht noch eine Antwort aus? Sie kommt nur, wenn weitergezeichnet wird
    #[cfg(feature = "editor")]
    pub fn picking(&self) -> bool {
        self.passes.editor.busy()
    }
    /// Das fertige Bild, bis zum nächsten Zeichnen
    pub fn picture(&self) -> Option<&Image> {
        self.t.as_ref().map(|t| &t.full.ldr)
    }
    /// Brennende Lampen und davon die mit gezeichneter Fläche
    pub fn lamp_counts(&self) -> [u32; 2] {
        let l = &self.passes.lighting.lamps.now;
        [l.count, l.shown]
    }
    /// Ein HDR-Bild steht in anderer Kurve da. Die Aufnahme zeigt nur ungefähr, was zu sehen war
    pub(crate) fn read_wide(&self, img: &Image) -> Result<(u32, u32, Vec<u8>)> {
        let size = img.w() as u64 * img.h() as u64 * 8;
        let b = self.gpu.buffer("capture", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(img, &b);
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let half: Vec<half::f16> = bytemuck::pod_collect_to_vec(&b.read()[..size as usize]);
        self.gpu.destroy_buffer(b);
        let (pq, paper) = (self.hdr == Some(HdrSpace::Pq), self.look.hdr.paper);
        let one = |(i, v): (usize, &half::f16)| match i % 4 {
            3 => 255,
            _ if pq => (from_pq(v.to_f32()) / paper).powf(1.0 / 2.2).mul_add(255.0, 0.5) as u8,
            _ => (v.to_f32().max(0.0) * 80.0 / paper).powf(1.0 / 2.2).mul_add(255.0, 0.5) as u8,
        };
        Ok((img.w(), img.h(), half.iter().enumerate().map(one).collect()))
    }
    pub fn render_size(&self) -> [u32; 2] {
        self.t.as_ref().map_or([0; 2], |t| t.res)
    }
}

/// Fertiges Bild in das Fenster kopieren.
pub fn show(cmd: &Cmd, picture: &Image, window: &Image) {
    cmd.discard(window);
    cmd.blit(picture, window);
    cmd.using(window, Use::Present);
}
/// Candela je Quadratmeter zu einem Wert der Kurve PQ
fn from_pq(v: f32) -> f32 {
    let p = v.clamp(0.0, 1.0).powf(1.0 / 78.84375);
    10000.0 * ((p - 0.835_937_5).max(0.0) / (18.851_563 - 18.6875 * p)).powf(1.0 / 0.159_301_76)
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

impl Drop for Renderer {
    fn drop(&mut self) {
        self.res.stream.finish();
    }
}
