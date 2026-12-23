//! Das fertige Bild auslesen, auch eines für HDR.
use crate::Renderer;
use anyhow::{Context, Result};
use skald_gpu::{Image, gpu_location_readback};

impl Renderer {
    /// Letztes Bild als RGBA8 lesen.
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        let i = self.picture().context("no frame has been rendered yet")?;
        if self.t.as_ref().is_some_and(|t| t.full.wide) { self.read_wide(i) } else { self.read(i) }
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
}
