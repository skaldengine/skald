//! Anzeigen des Spiels: Schrift, Flächen und Ringe über dem fertigen Bild.
use super::{Ctx, pipes::overlay};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Image, Pipe, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiPush {
    items: u64,
    size: [f32; 2],
    font: u32,
    pad: u32,
}

pub struct Ui {
    pipe: Pipe,
}
impl Ui {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.add(overlay("ui", "ui.slang", ["vs", "fs"], vk::Format::R8G8B8A8_UNORM)) }
    }
    /// `on`: das Bild, über dem die Anzeigen liegen
    pub fn record(&self, cmd: &Cmd, x: &Ctx, font: u32, on: &Image) {
        let items = &x.v.ui;
        if items.is_empty() {
            return;
        }
        let up = UiPush { items: cmd.data(items), size: x.t.out.map(|v| v as f32), font, pad: 0 };
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            c.bind(x.pl.get(self.pipe), &up);
            c.draw(items.len() as u32 * 6, 1);
        });
    }
}
