//! Das letzte Bild auslesen, ohne auf die Karte zu warten: erst bestellen, einige Bilder später abholen.
use crate::Renderer;
use anyhow::{Context, Result};
use skald_gpu::{Buffer, Gpu, gpu_location_readback};

pub struct Snapshot {
    buf: Buffer,
    size: [u32; 2],
    /// Stand der Karte, ab dem das Bild im Speicher liegt
    value: u64,
}
impl Renderer {
    pub fn snapshot(&self) -> Result<Snapshot> {
        let i = self.picture().context("no frame has been rendered yet")?;
        let size = i.w() as u64 * i.h() as u64 * 4;
        let buf = self.gpu.buffer("snapshot", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(i, &buf);
        self.gpu.submit(cmd, None)?;
        Ok(Snapshot { buf, size: [i.w(), i.h()], value: self.gpu.newest() })
    }
}
impl Snapshot {
    pub fn is_ready(&self, gpu: &Gpu) -> bool {
        gpu.is_done(self.value)
    }
    /// Breite, Höhe, RGBA8
    pub fn develop(self, gpu: &Gpu) -> (u32, u32, Vec<u8>) {
        let [w, h] = self.size;
        let mut d = self.buf.read()[..(w * h * 4) as usize].to_vec();
        d.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        gpu.destroy_buffer(self.buf);
        (w, h, d)
    }
}
