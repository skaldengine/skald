//! Einen Teil eines Bildes ersetzen, etwa neue Buchstaben auf dem Schriftbogen.
use super::Cmd;
use crate::{Image, Use};
use ash::vk;

impl Cmd {
    /// `at`: x, y, Breite, Höhe in der feinsten Stufe. `d` enthält genau diese Punkte, Zeile für Zeile.
    pub fn patch_image(&self, dst: &Image, at: [u32; 4], d: &[u8]) {
        let addr = self.data(d);
        let src = self.gpu.frames[self.idx].lock().ring.raw;
        self.using(dst, Use::CopyDst);
        let r = vk::BufferImageCopy::default()
            .buffer_offset(addr - self.ring.0)
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: dst.aspect,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_offset(vk::Offset3D { x: at[0] as i32, y: at[1] as i32, z: 0 })
            .image_extent(vk::Extent3D { width: at[2], height: at[3], depth: 1 });
        unsafe {
            self.gpu.dev.cmd_copy_buffer_to_image(self.raw(), src, dst.raw, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[r])
        }
    }
}
