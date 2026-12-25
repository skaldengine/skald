//! Die Zwischenbilder: so groß wie das Fenster und die Renderauflösung sie gerade brauchen.
use super::Renderer;
use crate::frame::{Inner, Method, Targets, Want};
use anyhow::Result;

impl Renderer {
    /// Zwischenbilder an Ausgabe, Renderauflösung und Inhalt der Szene anpassen. `more`: Gibt es Wasser, gibt es Glas?
    /// `live`: Das Spiel läuft, eine neue Renderauflösung darf ein paar Bilder später kommen, statt dieses aufzuhalten.
    pub(super) fn resize(&mut self, out: [u32; 2], more: [bool; 2], live: bool) -> Result<()> {
        let (scale, method, rays) = (self.quality.scale, Method::of(&self.upscaling.name), self.passes.rays.is_some());
        let more = more.map(|m| m && rays);
        let (want, wide) = (|more| Want::new(out, more, scale, method, rays), self.hdr.is_some());
        let Some(t) = self.t.as_mut().filter(|t| t.out == out && t.full.wide == wide) else {
            self.gpu.wait_idle();
            self.t.take().into_iter().for_each(|t| t.free(&self.gpu));
            self.reset_next = 1;
            self.t = Some(Targets::new(&self.gpu, want(more), wide)?);
            return Ok(());
        };
        if let Some(job) = self.coming.take_if(|j| !live || j.is_finished()) {
            let new = job.join().map_err(|_| anyhow::anyhow!("changing the resolution crashed"))??;
            if new.fits(want(more)) {
                t.swap(&self.gpu, new);
                self.reset_next = if self.reset_next == 1 { 1 } else { 2 };
            } else {
                new.free(&self.gpu);
            }
        }
        // Einmal da, bleibt der Platz dafür: Die nächste Szene hat meist auch Wasser und Glas
        let want = want([more[0] || t.water.is_some(), more[1] || t.glass.is_some()]);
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
}
