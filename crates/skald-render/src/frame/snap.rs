//! Kleines Bild des Augenblicks für Spielstände: das fertige Bild ohne Anzeigen, verkleinert und in den Hauptspeicher
//! kopiert. Kostet unter 0.1 ms, niemand wartet darauf: Es liegt ein paar Bilder später bereit.
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, FRAMES, Image, ImageDesc, gpu_location_readback, vk};

pub const SNAP: [u32; 2] = [480, 270];
#[derive(Default)]
pub struct Snap {
    made: Option<Made>,
    /// In welchem Bild die Kopie entsteht
    asked: bool,
    at: Option<u64>,
}
struct Made {
    /// Zwischengröße, damit nichts flimmert
    half: Image,
    small: Image,
    buf: Buffer,
}
impl Snap {
    pub fn ask(&mut self) {
        self.asked = true;
    }
    pub fn record(&mut self, cmd: &Cmd, ldr: &Image, n: u64) -> Result<()> {
        if !std::mem::take(&mut self.asked) {
            return Ok(());
        }
        if self.made.is_none() {
            let g = &cmd.gpu;
            let d = |n, k: u32| ImageDesc::d2(n, vk::Format::R8G8B8A8_UNORM, SNAP[0] * k, SNAP[1] * k).color();
            let buf = g.buffer("snap", (SNAP[0] * SNAP[1] * 4) as u64, gpu_location_readback())?;
            self.made = Some(Made { half: g.image(&d("snap half", 2))?, small: g.image(&d("snap", 1))?, buf });
        }
        let Some(m) = &self.made else { return Ok(()) };
        cmd.blit(ldr, &m.half);
        cmd.blit(&m.half, &m.small);
        cmd.copy_to_buffer(&m.small, &m.buf);
        self.at = Some(n);
        Ok(())
    }
    /// RGBA, sobald die Karte damit fertig ist
    pub fn take(&mut self, n: u64) -> Option<Vec<u8>> {
        self.at.take_if(|at| n > *at + FRAMES as u64)?;
        let mut px = self.made.as_ref()?.buf.read()[..(SNAP[0] * SNAP[1] * 4) as usize].to_vec();
        px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Some(px)
    }
}
