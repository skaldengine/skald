//! Die Zwischenbilder: so groß wie das Fenster und die Renderauflösung sie gerade brauchen.
use super::Renderer;
use crate::frame::{Inner, Method, Targets, Want};
use anyhow::Result;

impl Renderer {
    /// Zwischenbilder an Ausgabe, Renderauflösung und Wasser anpassen.
    /// `live`: Das Spiel läuft, eine neue Renderauflösung darf ein paar Bilder später kommen, statt dieses aufzuhalten.
    pub(super) fn resize(&mut self, out: [u32; 2], wet: bool, live: bool) -> Result<()> {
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
}
