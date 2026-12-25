#[cfg(target_arch = "wasm32")]
mod memory;
#[cfg(target_arch = "wasm32")]
mod page;
pub mod tape;

use anyhow::{Result, ensure};
use skald_render::{Look, web::Drawing};
use skald_wgpu::{Card, Frame, Image, Shaders, wgpu::TextureFormat, wgpu::TextureUsages};
use tape::Tape;

pub struct Player {
    pub tape: Tape,
    pub card: Card,
    drawing: Drawing,
}
impl Player {
    pub fn new(card: Card, tape: Tape, shaders: &str) -> Result<Self> {
        let shaders = Shaders::new(serde_json::from_str::<Vec<(String, String)>>(shaders)?);
        let (size, px) = &tape.font;
        let font = card.image("font", TextureFormat::R8Unorm, *size, 1, TextureUsages::empty());
        card.fill(&font, px, &[0]);
        let drawing = Drawing::new(&card, &shaders, font)?;
        let errors = card.errors();
        ensure!(errors.is_empty(), "{}", errors.join("\n"));
        Ok(Self { tape, card, drawing })
    }
    pub fn draw(&mut self, n: usize, look: &Look, then: impl FnOnce(Frame, &Image)) -> Result<()> {
        let view = self.tape.view(n)?;
        let mut f = Frame::new(&self.card);
        let picture = self.drawing.draw(&mut f, (&[view], &[]), self.tape.out, look)?;
        then(f, &picture);
        Ok(())
    }
}
