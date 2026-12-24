//! Zellen, nach denen ein Skript fragt, zurück in den Hauptspeicher holen. Niemand wartet darauf: Die Antwort liegt ein
//! paar Bilder später bereit. Fragt niemand, geschieht nichts.
use crate::own::{CellAnswer, MOST_ASKED};
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, FRAMES, gpu_location_readback};

#[derive(Default)]
struct Slot {
    back: Option<Buffer>,
    /// Was darin steht, sobald die Karte mit dem Bild fertig ist: Schritt und Nummer der Zelle
    what: Vec<(String, u32)>,
}
#[derive(Default)]
pub(super) struct Asked([Slot; FRAMES]);

impl Asked {
    fn slot(&mut self, n: u64) -> &mut Slot {
        &mut self.0[(n % FRAMES as u64) as usize]
    }
    /// `all`: Name des Schritts, Nummer der Zelle und wo in `pool` sie liegt (Byte)
    pub fn copy(&mut self, cmd: &Cmd, pool: &Buffer, all: Vec<(String, u32, u64)>, n: u64) -> Result<()> {
        let s = self.slot(n);
        s.what.clear();
        if all.is_empty() {
            return Ok(());
        }
        if s.back.is_none() {
            s.back = Some(cmd.gpu.buffer("asked cells", MOST_ASKED as u64 * 16, gpu_location_readback())?);
        }
        let Some(back) = &s.back else { return Ok(()) };
        for (k, (step, cell, at)) in all.into_iter().take(MOST_ASKED).enumerate() {
            cmd.copy_buffer(pool, at, back, k as u64 * 16, 16);
            s.what.push((step, cell));
        }
        Ok(())
    }
    /// Die Antworten aus dem Bild, das diesen Platz zuletzt benutzt hat. Jede kommt einmal
    pub fn take(&mut self, n: u64) -> Vec<CellAnswer> {
        let s = self.slot(n);
        let Some(back) = &s.back else { return vec![] };
        let all: &[[f32; 4]] = bytemuck::cast_slice(&back.read()[..MOST_ASKED * 16]);
        s.what.drain(..).zip(all).map(|((step, cell), v)| CellAnswer { step, cell, value: *v }).collect()
    }
}
