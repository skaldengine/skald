//! Zeichnet die Oberfläche mit unserem eigenen Renderer: ein Fenster nach dem anderen in sein eigenes Bild.
mod canvas;
mod textures;
mod top;

pub use canvas::Canvas;
pub use textures::{GAME, PICTURE, PREVIEW, Pictures, bindless};
pub use top::{Sight, Top};

use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use egui::{ClippedPrimitive, epaint::Primitive};
use skald_gpu::{Attach, Blend, Cmd, Gpu, Kind, Pipe, PipeDesc, Pipelines, ShaderPaths, vk};
use std::sync::Arc;

pub const FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    corners: u64,
    order: u64,
    size: [f32; 2],
    tex: u32,
    pad: u32,
}

/// Was ein Fenster in diesem Bild zeigt
pub struct Drawing {
    pub shapes: Vec<ClippedPrimitive>,
    pub textures: egui::TexturesDelta,
    /// Pixel je Punkt
    pub scale: f32,
    /// Größe in Pixeln
    pub size: [u32; 2],
}

/// Die Pipeline für alle Fenster. Eigene Pipelines, damit die Oberfläche schon steht, während das Spiel noch lädt.
pub struct Painter {
    pub pipelines: Pipelines,
    pipe: Pipe,
}
impl Painter {
    pub fn new(gpu: &Arc<Gpu>, mut paths: ShaderPaths) -> Result<Self> {
        paths.driver.set_file_name("editor.bin");
        let mut pipelines = Pipelines::new(gpu, paths)?;
        let pipe = pipelines.add(desc());
        pipelines.refresh()?;
        Ok(Self { pipelines, pipe })
    }
    /// `p`: Bilder der Engine, für [`PICTURE`] und [`PREVIEW`]
    pub fn draw(&self, cmd: &Cmd, c: &mut Canvas, d: &Drawing, p: Pictures) -> Result<()> {
        c.prepare(cmd, d)?;
        for p in p.iter().flatten() {
            cmd.sampled(&[p]);
        }
        let points = d.size.map(|v| v as f32 / d.scale);
        cmd.render(&[Attach { img: c.image()?, clear: Some([0.0, 0.0, 0.0, 1.0]) }], None, |cmd| {
            for s in &d.shapes {
                let Primitive::Mesh(m) = &s.primitive else { continue };
                let tex = c.textures.number(m.texture_id, p);
                let (Some(tex), Some(area)) = (tex, scissor(s.clip_rect, d)) else { continue };
                if m.indices.is_empty() {
                    continue;
                }
                unsafe { cmd.gpu.dev.cmd_set_scissor(cmd.raw(), 0, &[area]) };
                let (corners, order) = (cmd.data(&m.vertices), cmd.data(&m.indices));
                cmd.bind(self.pipelines.get(self.pipe), &Push { corners, order, size: points, tex, pad: 0 });
                cmd.draw(m.indices.len() as u32, 1);
            }
        });
        c.textures.free(&cmd.gpu, &d.textures);
        Ok(())
    }
}

fn desc() -> PipeDesc {
    use vk::ShaderStageFlags as S;
    PipeDesc {
        name: "editor ui",
        file: "editor_ui.slang",
        entries: vec![("vs", S::VERTEX), ("fs", S::FRAGMENT)],
        kind: Kind::Graphics {
            colors: vec![FORMAT],
            blend: Blend::Premul,
            depth: None,
            depth_write: false,
            depth_test: vk::CompareOp::ALWAYS,
            cull: vk::CullModeFlags::NONE,
        },
    }
}

/// Ausschnitt in Pixeln, `None` außerhalb des Fensters
fn scissor(r: egui::Rect, d: &Drawing) -> Option<vk::Rect2D> {
    let at = |v: f32, max: u32| ((v * d.scale).round().max(0.0) as u32).min(max);
    let (x0, y0) = (at(r.min.x, d.size[0]), at(r.min.y, d.size[1]));
    let (x1, y1) = (at(r.max.x, d.size[0]), at(r.max.y, d.size[1]));
    (x1 > x0 && y1 > y0).then_some(vk::Rect2D {
        offset: vk::Offset2D { x: x0 as i32, y: y0 as i32 },
        extent: vk::Extent2D { width: x1 - x0, height: y1 - y0 },
    })
}
