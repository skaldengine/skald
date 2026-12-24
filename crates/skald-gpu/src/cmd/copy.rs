//! Kopieren und Füllen: Buffer, Bilder und zwischen beiden.
use super::Cmd;
use crate::{Buffer, Image, Use};
use ash::vk;
use std::ops::Range;

impl Cmd {
    /// Quelle für Kopierbefehle aus dem Frame-Speicher.
    pub fn upload<T: bytemuck::NoUninit>(&self, dst: &Buffer, offset: u64, d: &[T]) {
        if d.is_empty() {
            return;
        }
        let src = self.put(d);
        let size = std::mem::size_of_val(d) as u64;
        unsafe {
            self.gpu.dev.cmd_copy_buffer(
                self.raw(),
                src.raw,
                dst.raw,
                &[vk::BufferCopy { src_offset: src.at, dst_offset: offset, size }],
            )
        };
    }
    /// Nur diese Stücke von `d` an ihre Plätze in `dst`: Sie reisen dicht gepackt und kommen mit einem Befehl an
    pub fn upload_parts<T: bytemuck::NoUninit>(&self, dst: &Buffer, d: &[T], parts: &[Range<usize>]) {
        let one = size_of::<T>() as u64;
        let (mut from, mut all) = (vk::Buffer::null(), Vec::with_capacity(parts.len()));
        for p in parts.iter().filter(|p| !p.is_empty()) {
            let src = self.put(&d[p.clone()]);
            // Der Speicher des Bildes besteht aus mehreren, wenn einer nicht reicht
            if src.raw != from {
                self.copy_all(from, dst, &all);
                (from, all) = (src.raw, vec![]);
            }
            all.push(vk::BufferCopy {
                src_offset: src.at,
                dst_offset: p.start as u64 * one,
                size: p.len() as u64 * one,
            });
        }
        self.copy_all(from, dst, &all);
    }
    fn copy_all(&self, from: vk::Buffer, dst: &Buffer, all: &[vk::BufferCopy]) {
        if !all.is_empty() {
            unsafe { self.gpu.dev.cmd_copy_buffer(self.raw(), from, dst.raw, all) };
        }
    }
    /// Unkomprimiertes Bild aus dem Frame-Speicher füllen.
    pub fn fill_image(&self, dst: &Image, d: &[u8]) {
        self.fill_part(dst, d, [0; 2], [dst.w(), dst.h()]);
    }
    /// Ein Rechteck darin füllen
    pub fn fill_part(&self, dst: &Image, d: &[u8], at: [u32; 2], size: [u32; 2]) {
        let src = self.put(d);
        self.using(dst, Use::CopyDst);
        let r = vk::BufferImageCopy::default()
            .buffer_offset(src.at)
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: dst.aspect,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_offset(vk::Offset3D { x: at[0] as i32, y: at[1] as i32, z: 0 })
            .image_extent(vk::Extent3D { width: size[0], height: size[1], depth: 1 });
        unsafe {
            let to = vk::ImageLayout::TRANSFER_DST_OPTIMAL;
            self.gpu.dev.cmd_copy_buffer_to_image(self.raw(), src.raw, dst.raw, to, &[r])
        }
    }
    pub fn fill(&self, b: &Buffer, offset: u64, size: u64, v: u32) {
        unsafe { self.gpu.dev.cmd_fill_buffer(self.raw(), b.raw, offset, size, v) }
    }
    /// Alles auf null, in allen Stufen
    pub fn clear(&self, img: &Image) {
        self.discard(img);
        self.using(img, Use::CopyDst);
        let all = vk::ImageSubresourceRange::default()
            .aspect_mask(img.aspect)
            .level_count(vk::REMAINING_MIP_LEVELS)
            .layer_count(vk::REMAINING_ARRAY_LAYERS);
        let (to, zero) = (vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ClearColorValue::default());
        unsafe { self.gpu.dev.cmd_clear_color_image(self.raw(), img.raw, to, &zero, &[all]) }
    }
    pub fn blit(&self, src: &Image, dst: &Image) {
        self.blit_to(src, dst, [0, 0], [dst.w(), dst.h()], false);
    }
    /// In ein Rechteck von `dst`, mit `flip` seitenverkehrt wie in einem Spiegel
    pub fn blit_to(&self, src: &Image, dst: &Image, at: [u32; 2], size: [u32; 2], flip: bool) {
        self.using(src, Use::CopySrc);
        self.using(dst, Use::CopyDst);
        let sub = |i: &Image| vk::ImageSubresourceLayers {
            aspect_mask: i.aspect,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        let [left, right] = if flip { [src.w(), 0] } else { [0, src.w()] };
        let corner = |x: u32, y: u32, z: i32| vk::Offset3D { x: x as i32, y: y as i32, z };
        unsafe {
            self.gpu.dev.cmd_blit_image(
                self.raw(),
                src.raw,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                dst.raw,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[vk::ImageBlit {
                    src_subresource: sub(src),
                    src_offsets: [corner(left, 0, 0), corner(right, src.h(), 1)],
                    dst_subresource: sub(dst),
                    dst_offsets: [corner(at[0], at[1], 0), corner(at[0] + size[0], at[1] + size[1], 1)],
                }],
                vk::Filter::LINEAR,
            )
        }
    }
    pub fn copy_to_buffer(&self, img: &Image, b: &Buffer) {
        self.using(img, Use::CopySrc);
        let r = vk::BufferImageCopy::default()
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: img.aspect,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            })
            .image_extent(vk::Extent3D { width: img.w(), height: img.h(), depth: img.size[2] });
        unsafe {
            self.gpu.dev.cmd_copy_image_to_buffer(
                self.raw(),
                img.raw,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                b.raw,
                &[r],
            )
        }
    }
    pub fn copy_buffer(&self, a: &Buffer, ao: u64, b: &Buffer, bo: u64, size: u64) {
        unsafe {
            self.gpu.dev.cmd_copy_buffer(
                self.raw(),
                a.raw,
                b.raw,
                &[vk::BufferCopy { src_offset: ao, dst_offset: bo, size }],
            )
        }
    }
}
