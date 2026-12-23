//! Das fertige Bild eines Fensters. Es wird danach ins Fenster kopiert oder ohne Fenster als Datei gespeichert.
use super::{Drawing, FORMAT, textures::Textures};
use anyhow::{Context, Result};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, gpu_location_readback};
use std::sync::Arc;

pub struct Canvas {
    gpu: Arc<Gpu>,
    image: Option<Image>,
    pub(super) textures: Textures,
}
impl Canvas {
    pub fn new(gpu: &Arc<Gpu>) -> Self {
        Self { gpu: gpu.clone(), image: None, textures: Textures::default() }
    }
    pub fn image(&self) -> Result<&Image> {
        self.image.as_ref().context("the editor window has not been drawn yet")
    }
    pub(super) fn prepare(&mut self, cmd: &Cmd, d: &Drawing) -> Result<()> {
        self.textures.update(cmd, &d.textures)?;
        if self.image.as_ref().is_none_or(|i| [i.w(), i.h()] != d.size) {
            let new = self.gpu.image(&ImageDesc::d2("editor", FORMAT, d.size[0], d.size[1]).color())?;
            self.image.replace(new).into_iter().for_each(|i| self.gpu.destroy_image(i));
        }
        Ok(())
    }
    /// Als RGBA8 lesen
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        let i = self.image()?;
        let size = i.w() as u64 * i.h() as u64 * 4;
        let b = self.gpu.buffer("editor capture", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(i, &b);
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let px = b.read()[..size as usize].to_vec();
        self.gpu.destroy_buffer(b);
        Ok((i.w(), i.h(), px))
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        self.textures.clear(&self.gpu);
        self.image.take().into_iter().for_each(|i| self.gpu.destroy_image(i));
    }
}
