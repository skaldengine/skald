//! Der Renderer von außen: anlegen und ein Bild rendern. Ausgelesen wird es in `wide.rs`.
mod noise;
mod place;
mod size;

use crate::{
    Look, Overlay, Pictures, Quality, Upscaler, Upscaling, View, WaterSet,
    fields::Fields,
    frame::{Counts, Effects, Inner, Last, Levels, Lists, Method, Portraits, Targets, Wish, flat::Flat},
    res::Resources,
    sides::Solid,
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_gpu::{Cmd, Gpu, HdrSpace, Image, Pipelines, ShaderPaths, Swapchain, Use};
use skald_work::part;
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    pub pipelines: Pipelines,
    pub res: Resources,
    pub quality: Quality,
    pub(crate) fields: Fields,
    /// Bilder ferner Bäume, dieselben für alle Kameras
    pub(crate) portraits: Portraits,
    /// Für Messungen: 1 = ohne Filmkorn und mit fester Belichtung, 2 = zusätzlich ein Vergleichsbild ansammeln
    pub reference: u32,
    /// Zum Messen einzeln abgeschaltet, siehe `frame/trial.rs`
    pub tests: u64,
    pub(crate) levels: Levels,
    /// Geschmack des Spielers
    pub look: Look,
    /// Alle Hochskalierer, auch die, die hier nicht gehen, und der gewählte
    pub upscalers: Vec<Upscaler>,
    pub upscaling: Upscaling,
    /// Farbraum des Bildschirms, `None` = gewöhnlich
    pub(crate) hdr: Option<HdrSpace>,
    pub(crate) passes: Solid,
    /// Teilchen in 3D, dieselben für alle Kameras
    pub(crate) effects: Option<Effects>,
    pub(crate) flat: Option<Box<Flat>>,
    pub(crate) t: Option<Targets>,
    /// Bilder für eine andere Renderauflösung, die gerade entstehen
    pub(crate) coming: Option<JoinHandle<Result<Inner>>>,
    /// Geteilter Bildschirm, siehe `split.rs`
    pub(crate) split: crate::split::Split,
    pub(crate) aside: crate::split::Aside,
    /// Spuren im Schnee beim nächsten Bild vergessen
    pub trail_fresh: bool,
    pub blue_noise: u32,
    pub font: u32,
    /// Erste Textur-Nummer und Anzahl der Feuer-Volumen
    /// Die Flamme der Engine
    pub fire_tex: Option<crate::VolumeTex>,
    _noise: Image,
    pub(crate) last: Last,
    /// Große Listen des letzten Bildes, siehe [`Lists`]
    pub(crate) lists: Lists,
    /// Werte für Shader des Spiels, jetzt und im letzten Bild
    pub(crate) own: crate::own::Table,
    /// Summe der Verschiebungen seit dem letzten Schnitt, siehe [`Self::shift`]
    pub(crate) origin: Vec3,
    /// Nummer des Bildes
    pub(crate) n: u64,
    /// Alle Bilder seit dem Start. Zählt nie zurück
    pub(crate) clock: u64,
    pub stats: Counts,
    /// Das Spiel läuft: Fehlende Geometrie kommt ein paar Bilder später. Sonst wartet das nächste Bild auf sie
    pub live: bool,
    /// Es wird gerade gemessen, was die Schritte kosten, auch wenn die Uhr steht
    pub measuring: bool,
    /// Ohne `live`: Nach dem letzten Bild kam Geometrie dazu, das nächste sieht also anders aus
    pub filled: bool,
    /// Figur aus `View::probe` und um wie viele Blendenstufen sie heller ist als ihr Hintergrund
    pub contrast: Option<(u32, f32)>,
    /// Was in den Zellen aus `View::asked` stand
    pub cells: crate::CellAnswers,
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
    /// Danach fehlt noch die Seite, die die Szene braucht: [`Self::ready_3d`] oder [`Self::ready_2d`]
    pub fn new(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<Self> {
        let (mut r, pipelines) = Self::bare(gpu, shaders)?;
        r.pipelines = pipelines;
        Ok(r)
    }
    /// Noch ohne Shader: Er kann schon alles aufnehmen, aber nichts zeichnen. Der Aufrufer legt in den Pipelines die
    /// Seite an, die er braucht ([`Self::begin`]), übersetzt sie inzwischen und setzt sie dann ein.
    pub fn bare(gpu: &Arc<Gpu>, shaders: ShaderPaths) -> Result<(Self, Pipelines)> {
        let pipelines = Pipelines::new(gpu, shaders.clone())?;
        let r = Self {
            passes: Solid::default(),
            effects: None,
            flat: None,
            res: Resources::new(gpu)?,
            quality: Default::default(),
            fields: Fields::default(),
            portraits: Portraits::default(),
            reference: 0,
            tests: 0,
            levels: Levels::default(),
            look: Default::default(),
            upscalers: vec![],
            upscaling: Default::default(),
            hdr: None,
            t: None,
            coming: None,
            split: Default::default(),
            aside: Default::default(),
            trail_fresh: true,
            _noise: noise::cube(gpu)?,
            blue_noise: 0,
            font: 0,
            fire_tex: None,
            last: Last::default(),
            lists: Lists::default(),
            own: Default::default(),
            origin: Vec3::ZERO,
            n: 0,
            clock: 0,
            stats: Counts::default(),
            live: false,
            measuring: false,
            filled: false,
            contrast: None,
            cells: Default::default(),
            reset_next: 1,
            skies: HashMap::new(),
            pictures: HashMap::new(),
            luts: HashMap::new(),
            pipelines: Pipelines::none(gpu, shaders),
            gpu: gpu.clone(),
        };
        Ok((r, pipelines))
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
        if v.flat.is_some() {
            self.whole_again();
            return self.render_flat(std::slice::from_ref(v), &[], out, swap, top);
        }
        self.ready_3d()?;
        self.whole_again();
        self.hdr = swap.and_then(|s| s.hdr);
        // Im Fenster nur, wenn es zwei Bilder nacheinander zeigen kann
        let twice = self.upscaling.frames > 0 && top.is_none() && swap.is_none_or(|s| s.shows_twice());
        let mut cmd = self.compose(v, out, swap.is_some(), twice)?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, self.picture().context("there are no render targets")?)?;
        }
        self.n += 1;
        let stale = self.present(cmd, swap, top.as_deref())?;
        self.complete(1)?;
        Ok(stale)
    }
    /// Alles für ein Bild vorbereiten und aufnehmen. `live`: Es geht in ein Fenster, `twice`: mit errechnetem Bild davor
    pub(crate) fn compose(&mut self, v: &View, out: [u32; 2], live: bool, twice: bool) -> Result<Cmd> {
        if let Some(f) = &mut self.flat {
            f.rest();
        }
        let ready = skald_work::enter("prepare");
        self.res.commit()?;
        self.passes.water.prepare(&self.gpu, v)?;
        self.passes.weather.prepare(&self.gpu, &v.air, out)?;
        if let Some(r) = &mut self.passes.rays {
            r.contact.prepare(&self.gpu, &v.env)?;
        }
        let clear = self.res.any_clear(v);
        self.resize(out, [self.passes.water.is_wet(), clear], live)?;
        self.generate(twice)?;
        let wish = Wish { quality: self.quality, look: self.look, out };
        self.passes.fit(&self.gpu, v, &wish, self.n, live)?;
        if let (Some(t), Some(r)) = (&self.t, &mut self.passes.rays) {
            r.skin.prepare(&self.gpu, t, self.res.any_skin(), live)?;
        }
        drop(ready);
        let mut cmd = {
            part!("wait for the card");
            self.gpu.begin()?
        };
        part!("record");
        self.record(&mut cmd, v)?;
        self.aside.note(self.n);
        self.clock += 1;
        if std::mem::take(&mut self.passes.upscale.news) {
            self.upscalers = self.passes.upscale.list(&self.gpu);
        }
        Ok(cmd)
    }
    /// Abschicken und zeigen. Rückgabe: Fenster muss neu angelegt werden.
    pub(crate) fn present(&self, cmd: Cmd, swap: Option<&Swapchain>, top: Option<&dyn Overlay>) -> Result<bool> {
        let Some(s) = swap else {
            part!("submit");
            return self.gpu.submit(cmd, None);
        };
        // Erst das errechnete Bild von davor, dann das gezeichnete
        let full = &self.t.as_ref().context("there are no render targets")?.full;
        let made = self.passes.framegen.made && !self.is_split();
        let mid = full.between.as_ref().filter(|_| made).map(|b| &b.mid);
        let mut shots = vec![];
        let last = top.and_then(|t| t.shown()).or(self.picture()).unwrap_or(&full.ldr);
        for img in mid.into_iter().chain([last]) {
            let Some(shot) = s.acquire()? else {
                // Was schon geholt ist, gibt das neue Fenster zurück
                self.gpu.submit(cmd, None)?;
                return Ok(true);
            };
            show(&cmd, img, &s.images[shot.image as usize]);
            shots.push(shot);
        }
        part!("submit");
        self.gpu.submit(cmd, Some((s, &shots)))
    }

    /// Alles holen, was die letzten `count` Bilder vermisst haben, je Kamera eines. Im laufenden Spiel wartet niemand
    pub(crate) fn complete(&mut self, count: usize) -> Result<()> {
        if self.live {
            return Ok(());
        }
        self.gpu.wait_submitted()?;
        self.filled = false;
        for k in 0..count {
            self.exchange(k);
            let n = self.clock - (count - k) as u64;
            self.res.stream.answers(self.passes.geometry.sieve.answers(n), self.clock);
            let seen = self.passes.geometry.sieve.counts(n).copies;
            self.exchange(k);
            self.filled |= self.fields.cramped(seen);
            self.filled |= self.res.stream_all(self.clock)?;
        }
        Ok(())
    }

    /// Diese Gewässer gelten bald, siehe `View::water`
    pub fn expect_water(&mut self, set: &Arc<WaterSet>) {
        if !self.is_3d() {
            return;
        }
        let mut first = true;
        self.each_pane(|r| {
            // Weitere Kameras nur, solange sie zeichnen. Sonst holte jede ihr Wasser mitten im Bild
            if std::mem::take(&mut first) || r.t.is_some() {
                r.passes.water.expect(&r.gpu, set);
            }
        });
    }
    /// Antwort auf `EditView::pick`, einmal abzuholen
    #[cfg(feature = "editor")]
    pub fn picked(&mut self) -> Option<crate::Picked> {
        if self.is_3d() { self.passes.editor.answer.take() } else { None }
    }
    /// Steht noch eine Antwort aus? Sie kommt nur, wenn weitergezeichnet wird
    #[cfg(feature = "editor")]
    pub fn picking(&self) -> bool {
        self.is_3d() && self.passes.editor.busy()
    }
}

/// Fertiges Bild in das Fenster kopieren.
pub fn show(cmd: &Cmd, picture: &Image, window: &Image) {
    cmd.discard(window);
    cmd.blit(picture, window);
    cmd.using(window, Use::Present);
}
impl Drop for Renderer {
    fn drop(&mut self) {
        self.res.stream.finish();
    }
}
