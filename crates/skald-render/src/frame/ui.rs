//! Anzeigen des Spiels: Schrift, Flächen und Ringe über dem fertigen Bild.
use super::{
    Ctx,
    pipes::{F16, overlay},
};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Pipe, Pipelines, vk};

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
    /// Dasselbe in ein HDR-Bild
    wide: Pipe,
}
impl Ui {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut pipe = |name, format| pl.add(overlay(name, "ui.slang", ["vs", "fs"], format));
        Self { pipe: pipe("ui", vk::Format::R8G8B8A8_UNORM), wide: pipe("ui hdr", F16) }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, font: u32) {
        let items = &x.v.ui;
        if items.is_empty() {
            return;
        }
        let up = UiPush { items: cmd.data(items), size: x.t.out.map(|v| v as f32), font, pad: 0 };
        cmd.render(&[Attach { img: &x.t.full.ldr, clear: None }], None, |c| {
            c.bind(x.pl.get(if x.t.full.wide { self.wide } else { self.pipe }), &up);
            c.draw(items.len() as u32 * 6, 1);
        });
    }
}
