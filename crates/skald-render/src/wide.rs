//! Das fertige Bild auslesen, auch mit mehr als 8 Bit je Kanal und in HDR10.
use crate::Renderer;
use anyhow::{Context, Result};
use skald_gpu::{HdrSpace, Image, gpu_location_readback};

impl Renderer {
    /// Letztes Bild als RGBA8 lesen.
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        let picture = self.picture().context("no frame has been rendered yet")?;
        let flat = || self.flat.as_ref().is_some_and(|f| f.wide());
        if self.t.as_ref().map_or_else(flat, |t| t.full.wide) { self.read_wide(picture) } else { self.read(picture) }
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
}

/// Candela je Quadratmeter zu einem Wert der Kurve PQ
fn from_pq(v: f32) -> f32 {
    let p = v.clamp(0.0, 1.0).powf(1.0 / 78.84375);
    10000.0 * ((p - 0.835_937_5).max(0.0) / (18.851_563 - 18.6875 * p)).powf(1.0 / 0.159_301_76)
}
