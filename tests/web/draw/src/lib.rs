#[cfg(target_arch = "wasm32")]
mod keep;
#[cfg(target_arch = "wasm32")]
mod memory;
#[cfg(target_arch = "wasm32")]
mod own;
#[cfg(target_arch = "wasm32")]
mod page;
pub mod round;
#[cfg(target_arch = "wasm32")]
mod ship;
pub mod tape;

use anyhow::{Result, ensure};
use skald_render::{Look, View, web::Drawing};
use skald_wgpu::{Card, Frame, Image, Shaders, wgpu::TextureFormat, wgpu::TextureUsages};

pub struct Painter {
    pub card: Card,
    drawing: Drawing,
}
impl Painter {
    pub fn new(card: Card, shaders: &str, (size, px): ([u32; 2], &[u8])) -> Result<Self> {
        let shaders = Shaders::new(serde_json::from_str::<Vec<(String, String)>>(shaders)?);
        let font = card.image("font", TextureFormat::R8Unorm, size, 1, TextureUsages::empty());
        card.fill(&font, px, &[0]);
        let drawing = Drawing::new(&card, &shaders, font)?;
        let errors = card.errors();
        ensure!(errors.is_empty(), "{}", errors.join("\n"));
        Ok(Self { card, drawing })
    }
    pub fn draw(&mut self, view: View, out: [u32; 2], look: &Look, then: impl FnOnce(Frame, &Image)) -> Result<()> {
        let mut f = Frame::new(&self.card);
        let picture = self.drawing.draw(&mut f, (&[view], &[]), out, look)?;
        then(f, &picture);
        Ok(())
    }
}
