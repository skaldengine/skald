//! Die zwei Seiten des Renderers: die Schritte für 3D und die für 2D. Jede entsteht erst, wenn eine Szene sie braucht.
//! Ein reines 2D-Spiel übersetzt so keinen einzigen Shader für 3D und braucht auch keine Karte, die ihn ausführen kann.
use crate::{
    Overlay, Part, Quality, Rare, Renderer, View,
    frame::{
        Effects, Passes,
        flat::{Flat, Set},
        ui::alone,
    },
    own::{ShaderFile, Shelf},
    show,
};
use anyhow::{Context, Result, ensure};
use skald_gpu::{Extra, Gpu, Image, Pipelines, Swapchain};
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
    thread::JoinHandle,
};

/// Was gleich zu Beginn übersetzt wird
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Side {
    /// Shader des Spiels
    pub own: Vec<ShaderFile>,
    /// Die erste Szene ist flach
    pub flat: bool,
    /// Eine andere Szene braucht die andere Seite, und sie soll schon jetzt entstehen
    pub both: bool,
    /// Irgendeine Szene zeigt eine Landschaft. Zählt nur in einem fertigen Spiel
    pub land: bool,
    /// Große Schritte, die Szenen und Materialien brauchen
    pub rare: Rare,
    /// Womit gezeichnet wird
    pub quality: Quality,
}

/// Schritte für 3D. Vor [`Renderer::ready_3d`] gibt es sie nicht
#[derive(Default)]
pub(crate) struct Solid(Option<Box<Passes>>);
impl Solid {
    pub(crate) fn is_there(&self) -> bool {
        self.0.is_some()
    }
}
impl Deref for Solid {
    type Target = Passes;
    #[inline]
    fn deref(&self) -> &Passes {
        self.0.as_ref().expect("the 3D side of the renderer has not been started")
    }
}
impl DerefMut for Solid {
    #[inline]
    fn deref_mut(&mut self) -> &mut Passes {
        self.0.as_mut().expect("the 3D side of the renderer has not been started")
    }
}

fn solid(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Passes> {
    ensure!(
        gpu.extras.has(Extra::World),
        "This scene is 3D, and {} cannot draw it: that needs mesh shaders and ray queries (RTX 20, RX 6000, \
         Arc A or newer). 2D scenes run. `skald doctor` lists what is missing.",
        gpu.limits.name
    );
    Passes::new(gpu, pl)
}

impl Renderer {
    /// Alles für 3D-Szenen bereit machen. Beim ersten Mal dauert es, danach kostet es nichts
    pub fn ready_3d(&mut self) -> Result<()> {
        if self.passes.0.is_none() {
            let p = solid(&self.gpu, &mut self.pipelines)?;
            if self.effects.is_none() {
                self.effects = Some(Effects::new(&self.gpu, &mut self.pipelines)?);
            }
            self.pipelines.refresh()?;
            self.set_3d(p);
        }
        Ok(())
    }
    /// Noch einmal alle Schritte für 3D, für eine weitere Kamera. Ihre Shader sind schon übersetzt
    pub(crate) fn one_more(&mut self) -> Result<Solid> {
        let p = solid(&self.gpu, &mut self.pipelines)?;
        self.pipelines.refresh()?;
        Ok(Solid(Some(Box::new(p))))
    }
    fn set_3d(&mut self, p: Passes) {
        self.upscalers = p.upscale.list(&self.gpu);
        self.passes.0 = Some(Box::new(p));
    }
    /// Beim Start: Die Seite für die erste Szene in `pl` anlegen, siehe [`Self::bare`]. Die Shader für 3D übersetzt danach
    /// der Aufrufer, die wenigen für 2D sind gleich fertig. `lenient`: siehe [`Self::ready_for`]
    pub fn begin(&mut self, pl: &mut Pipelines, side: &Side, lenient: bool) -> Result<()> {
        self.take_shaders(Some(&mut *pl), &side.own, lenient)?;
        if side.flat {
            let mut f = Flat::new(&self.gpu, pl)?;
            pl.refresh()?;
            f.paint.effects(pl)?;
            self.flat = Some(Box::new(f));
        }
        // Kann die Karte kein 3D, laufen die flachen Szenen trotzdem, und erst die andere sagt, woran es liegt
        if !side.flat || side.both && self.gpu.extras.has(Extra::World) {
            let p = solid(&self.gpu, pl)?;
            self.effects = Some(Effects::new(&self.gpu, pl)?);
            pl.soon(p.rare(side.rare).chain(p.lighting.wanted(&side.quality, side.rare.decals || side.rare.clear)));
            if skald_files::finished() {
                pl.soon(p.geometry.sleepers(side.land, side.rare));
            }
            self.set_3d(p);
        }
        if !side.flat && side.both {
            let mut f = Flat::new(&self.gpu, pl)?;
            f.paint.enlist(pl)?;
            self.flat = Some(Box::new(f));
        }
        Ok(())
    }
    /// Alles für 2D-Szenen bereit machen
    pub fn ready_2d(&mut self) -> Result<()> {
        if self.flat.is_none() {
            let mut f = Flat::new(&self.gpu, &mut self.pipelines)?;
            self.pipelines.refresh()?;
            // Hat das Spiel mit einer 3D-Szene begonnen, kennt diese Seite seine Shader noch nicht
            f.paint.effects(&mut self.pipelines)?;
            self.flat = Some(Box::new(f));
        }
        Ok(())
    }
    /// Shader des Spiels übersetzen und einsetzen, wenn sie andere sind als bisher. Taugen sie nichts, bleiben die alten.
    /// `pl`: noch nicht eingesetzte Pipelines, sonst die eigenen
    fn take_shaders(&mut self, pl: Option<&mut Pipelines>, own: &[ShaderFile], lenient: bool) -> Result<()> {
        let mut shelf = Shelf::load(own);
        let old = self.res.own.shelf.clone();
        if *old == shelf {
            return Ok(());
        }
        let running = pl.is_none() && self.is_3d();
        let pl = pl.unwrap_or(&mut self.pipelines);
        // Ein fertiges Spiel wurde beim Bauen geprüft und hat keinen Übersetzer
        if !skald_files::finished() {
            shelf.sift(pl.paths());
        }
        if !lenient {
            // Wer noch nie lief, hält die anderen nicht auf
            shelf.newly(&old)?;
        }
        if *old == shelf {
            return Ok(());
        }
        let before = pl.set_own(shelf.own()?);
        if running && let Err(e) = pl.refresh() {
            pl.restore_own(before);
            pl.refresh()?;
            return Err(e);
        }
        self.res.set_shaders(shelf);
        Ok(())
    }
    /// Die Seite für eine flache oder eine räumliche Szene, samt den Shadern des Spiels. Alle auf einmal, damit im Spiel
    /// nichts stockt. `lenient`: Kaputte Shader sind kein Fehler, an ihrer Stelle zeichnet die Engine, und
    /// [`crate::Resources::misfit`] sagt, was zu beheben ist
    pub fn ready_for(&mut self, own: Vec<ShaderFile>, flat: bool, lenient: bool) -> Result<()> {
        self.take_shaders(None, &own, lenient)?;
        if !flat {
            return self.ready_3d();
        }
        self.ready_2d()?;
        let mut all = self.flat.iter_mut().chain(&mut self.aside.flat);
        all.try_for_each(|f| f.paint.effects(&mut self.pipelines))
    }
    /// Gibt es die Schritte für 3D schon?
    pub fn is_3d(&self) -> bool {
        self.passes.0.is_some()
    }
    /// Ein Bild einer 2D-Szene. Mehrere Ansichten: ein geteilter Bildschirm, `parts` sagt, wo sie liegen
    pub(crate) fn render_flat(
        &mut self,
        views: &[View],
        parts: &[Part],
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        self.ready_2d()?;
        if let Some(t) = self.t.take() {
            // Die großen Zwischenbilder für 3D braucht jetzt niemand
            self.gpu.wait_idle();
            t.free(&self.gpu);
            if let Some(Ok(Ok(new))) = self.coming.take().map(JoinHandle::join) {
                new.free(&self.gpu);
            }
        }
        self.hdr = swap.and_then(|s| s.hdr);
        let Some(f) = &mut self.flat else { return Ok(false) };
        let mut cmd = self.gpu.begin()?;
        let ui = views.first().map_or(0, |v| alone(&cmd, &self.res, v));
        let set = Set { font: self.font, ui, n: self.n, look: &self.look, hdr: self.hdr };
        f.record(&mut cmd, &mut self.pipelines, (views, parts), out, &set)?;
        let ldr = f.picture().context("there are no render targets")?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, ldr)?;
        }
        self.n += 1;
        self.clock += 1;
        self.filled = false;
        let Some(s) = swap else { return self.gpu.submit(cmd, None) };
        let last = top.as_ref().and_then(|t| t.shown()).unwrap_or(ldr);
        let Some(shot) = s.acquire()? else {
            self.gpu.submit(cmd, None)?;
            return Ok(true);
        };
        show(&cmd, last, &s.images[shot.image as usize]);
        self.gpu.submit(cmd, Some((s, &[shot])))
    }
    /// Das fertige Bild, bis zum nächsten Zeichnen
    pub fn picture(&self) -> Option<&Image> {
        match &self.t {
            Some(t) => self.split.whole.as_ref().or(Some(&t.full.ldr)),
            None => self.flat.as_ref().and_then(|f| f.picture()),
        }
    }
    pub fn render_size(&self) -> [u32; 2] {
        match &self.t {
            Some(t) => t.res,
            None => self.flat.as_ref().map_or([0; 2], |f| f.size()),
        }
    }
    /// Brennende Lampen und davon die mit gezeichneter Fläche
    pub fn lamp_counts(&self) -> [u32; 2] {
        let l = self.passes.0.as_ref().map(|p| &p.lighting.lamps.now);
        l.map_or([0; 2], |l| [l.count, l.shown])
    }
    /// Das nächste Bild klein und ohne Anzeigen aufheben, [`Self::snapped`] gibt es ein paar Bilder später heraus
    pub fn snap(&mut self) {
        match &mut self.flat {
            Some(f) if self.t.is_none() => f.snap.ask(),
            _ => self.passes.snap.ask(),
        }
    }
    /// RGBA in der Größe [`crate::SNAP`]
    pub fn snapped(&mut self) -> Option<Vec<u8>> {
        let flat = self.flat.as_mut().and_then(|f| f.snap.take(self.n));
        flat.or_else(|| self.passes.0.as_mut().and_then(|p| p.snap.take(self.n)))
    }
}
