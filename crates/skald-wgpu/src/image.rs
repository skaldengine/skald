use crate::Card;
use std::sync::atomic::{AtomicU64, Ordering};
use wgpu::*;

static MADE: AtomicU64 = AtomicU64::new(1);

pub(crate) fn number() -> u64 {
    MADE.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone)]
pub struct Image {
    pub(crate) id: u64,
    pub texture: Texture,
    pub(crate) view: TextureView,
    pub size: [u32; 2],
    pub levels: u32,
    pub format: TextureFormat,
}
impl Image {
    pub fn level(&self, n: u32) -> Self {
        let view = self.texture.create_view(&TextureViewDescriptor {
            base_mip_level: n,
            mip_level_count: Some(1),
            ..Default::default()
        });
        Self { id: number(), view, size: self.size.map(|s| (s >> n).max(1)), levels: 1, ..self.clone() }
    }
    pub(crate) fn place(&self, level: u32, at: [u32; 2]) -> TexelCopyTextureInfo<'_> {
        let origin = Origin3d { x: at[0], y: at[1], z: 0 };
        TexelCopyTextureInfo { texture: &self.texture, mip_level: level, origin, aspect: TextureAspect::All }
    }
}
pub(crate) fn extent(s: [u32; 2]) -> Extent3d {
    Extent3d { width: s[0], height: s[1], depth_or_array_layers: 1 }
}

pub struct Buffer {
    pub(crate) id: u64,
    pub(crate) raw: wgpu::Buffer,
}

impl Card {
    pub fn image(&self, name: &str, format: TextureFormat, size: [u32; 2], levels: u32, more: TextureUsages) -> Image {
        let copies = TextureUsages::COPY_SRC | TextureUsages::COPY_DST;
        let texture = self.device.create_texture(&TextureDescriptor {
            label: Some(name),
            size: extent(size),
            mip_level_count: levels,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: TextureUsages::TEXTURE_BINDING | copies | more,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Image { id: number(), texture, view, size, levels, format }
    }
    pub fn fill(&self, image: &Image, px: &[u8], offsets: &[u64]) {
        for (n, &from) in offsets.iter().enumerate() {
            let size = image.size.map(|s| (s >> n).max(1));
            self.write(image, n as u32, ([0; 2], size), &px[from as usize..]);
        }
    }
    pub fn patch(&self, image: &Image, [x, y, w, h]: [u32; 4], px: &[u8]) {
        self.write(image, 0, ([x, y], [w, h]), px);
    }
    fn write(&self, image: &Image, level: u32, (at, size): ([u32; 2], [u32; 2]), px: &[u8]) {
        let row = size[0] * image.format.block_copy_size(None).unwrap_or(4);
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        let all = (row * size[1]) as usize;
        self.queue.write_texture(image.place(level, at), &px[..all], layout, extent(size));
    }
    pub fn buffer(&self, name: &str, size: u64) -> Buffer {
        let usage = BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_DST | BufferUsages::COPY_SRC;
        let desc = BufferDescriptor { label: Some(name), size, usage, mapped_at_creation: false };
        Buffer { id: number(), raw: self.device.create_buffer(&desc) }
    }
}
