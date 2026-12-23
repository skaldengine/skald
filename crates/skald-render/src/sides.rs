//! Die zwei Seiten des Renderers: die Schritte für 3D und die für 2D. Jede entsteht erst, wenn eine Szene sie braucht.
//! Ein reines 2D-Spiel übersetzt so keinen einzigen Shader für 3D und braucht auch keine Karte, die ihn ausführen kann.
use crate::{
    Overlay, Renderer, View,
    frame::{Passes, flat::Flat},
    show,
};
use anyhow::{Context, Result};
use skald_gpu::{Image, Swapchain};
use std::ops::{Deref, DerefMut};

/// Schritte für 3D. Vor [`Renderer::ready_3d`] gibt es sie nicht
#[derive(Default)]
pub(crate) struct Solid(Option<Box<Passes>>);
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

impl Renderer {
    /// Alles für 3D-Szenen bereit machen. Beim ersten Mal dauert es, danach kostet es nichts
    pub fn ready_3d(&mut self) -> Result<()> {
        if self.passes.0.is_none() {
            let p = Passes::new(&self.gpu, &mut self.pipelines)?;
            self.pipelines.refresh()?;
            self.upscalers = p.upscale.list(&self.gpu);
            self.passes.0 = Some(Box::new(p));
        }
        Ok(())
    }
    /// Alles für 2D-Szenen bereit machen
    pub fn ready_2d(&mut self) -> Result<()> {
        if self.flat.is_none() {
            let f = Flat::new(&self.gpu, &mut self.pipelines)?;
            self.pipelines.refresh()?;
            self.flat = Some(Box::new(f));
        }
        Ok(())
    }
    /// Eigene Shader des Spiels für Bilder in 2D, alle auf einmal, damit im Spiel nichts stockt
    pub fn effects(&mut self, folder: std::path::PathBuf, names: &[String]) -> Result<()> {
        self.pipelines.own = Some(folder);
        self.flat.as_mut().map_or(Ok(()), |f| f.paint.effects(&mut self.pipelines, names))
    }
    /// Gibt es die Schritte für 3D schon?
    pub fn is_3d(&self) -> bool {
        self.passes.0.is_some()
    }
    /// Ein Bild einer 2D-Szene
    pub(crate) fn render_flat(
        &mut self,
        v: &View,
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        self.ready_2d()?;
        if let Some(t) = self.t.take() {
            // Die großen Zwischenbilder für 3D braucht jetzt niemand
            self.gpu.wait_idle();
            t.free(&self.gpu);
        }
        self.hdr = None;
        let (Some(w), Some(f)) = (&v.flat, &mut self.flat) else { return Ok(false) };
        let mut cmd = self.gpu.begin()?;
        f.record(&mut cmd, &mut self.pipelines, v, w, out, self.font, self.n)?;
        let ldr = f.picture().context("there are no render targets")?;
        if let Some(t) = &mut top {
            t.draw(&mut cmd, ldr)?;
        }
        self.n += 1;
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
            Some(t) => Some(&t.full.ldr),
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
