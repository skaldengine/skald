//! Zeichnen in Farb- und Tiefenbilder.
use super::Cmd;
use crate::{Buffer, Image, Use};
use ash::vk;

pub struct Attach<'a> {
    pub img: &'a Image,
    pub clear: Option<[f32; 4]>,
}

impl Cmd {
    pub fn render(&self, colors: &[Attach], depth: Option<Attach>, f: impl FnOnce(&Self)) {
        let first = colors.first().or(depth.as_ref()).unwrap().img;
        let (w, h) = (first.w(), first.h());
        self.gpu.step(self.raw, "draw");
        for c in colors {
            self.using(c.img, Use::Color);
        }
        let info = |a: &Attach, layout, ds: bool| {
            let clear = a.clear.unwrap_or([0.0; 4]);
            vk::RenderingAttachmentInfo::default()
                .image_view(a.img.view)
                .image_layout(layout)
                .load_op(if a.clear.is_some() { vk::AttachmentLoadOp::CLEAR } else { vk::AttachmentLoadOp::LOAD })
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(if ds {
                    vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: clear[0], stencil: 0 } }
                } else {
                    vk::ClearValue { color: vk::ClearColorValue { float32: clear } }
                })
        };
        let ca: Vec<_> = colors.iter().map(|c| info(c, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, false)).collect();
        let da;
        let mut ri = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: Default::default(), extent: vk::Extent2D { width: w, height: h } })
            .layer_count(1)
            .color_attachments(&ca);
        if let Some(d) = &depth {
            self.using(d.img, Use::Depth);
            da = info(d, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, true);
            ri = ri.depth_attachment(&da);
        }
        unsafe {
            let d = &self.gpu.dev;
            d.cmd_begin_rendering(self.raw(), &ri);
            d.cmd_set_viewport(
                self.raw,
                0,
                &[vk::Viewport { x: 0.0, y: 0.0, width: w as f32, height: h as f32, min_depth: 0.0, max_depth: 1.0 }],
            );
            d.cmd_set_scissor(
                self.raw,
                0,
                &[vk::Rect2D { offset: Default::default(), extent: vk::Extent2D { width: w, height: h } }],
            );
            f(self);
            d.cmd_end_rendering(self.raw);
        }
    }
    /// Ab hier auf ein größeres Bild zeichnen, von dem dieses der Teil ab `at` ist
    pub fn part_of(&self, at: [u32; 2], whole: [u32; 2]) {
        let v = vk::Viewport {
            x: -(at[0] as f32),
            y: -(at[1] as f32),
            width: whole[0] as f32,
            height: whole[1] as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        unsafe { self.gpu.dev.cmd_set_viewport(self.raw, 0, &[v]) }
    }
    pub fn bind<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P) {
        self.bind_bytes(pipe, bytemuck::bytes_of(p));
    }
    pub(crate) fn bind_bytes(&self, pipe: vk::Pipeline, p: &[u8]) {
        self.push(p);
        unsafe { self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::GRAPHICS, pipe) }
    }
    pub fn draw(&self, verts: u32, inst: u32) {
        unsafe { self.gpu.dev.cmd_draw(self.raw, verts, inst, 0, 0) }
    }
    pub fn draw_indirect(&self, b: &Buffer, offset: u64) {
        unsafe { self.gpu.dev.cmd_draw_indirect(self.raw, b.raw, offset, 1, 16) }
    }
    pub fn mesh_tasks_indirect(&self, b: &Buffer, offset: u64) {
        let Some(mesh) = &self.gpu.mesh else { return };
        unsafe { mesh.cmd_draw_mesh_tasks_indirect(self.raw, b.raw, offset, 1, 12) }
    }
}
