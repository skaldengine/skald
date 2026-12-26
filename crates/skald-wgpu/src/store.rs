use skald_draw::BLOCK;
use std::num::NonZeroU64;
use wgpu::*;

pub const STEP: usize = 256;

pub struct Store {
    table: Buffer,
    blocks: Buffer,
    pub group: BindGroup,
}
impl Store {
    pub fn layout(device: &Device) -> BindGroupLayout {
        let table = |binding| entry(binding, BufferBindingType::Storage { read_only: true }, false);
        let block = entry(2, BufferBindingType::Uniform, true);
        device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("tables"),
            entries: &[table(0), table(1), block],
        })
    }
    pub fn new(device: &Device, layout: &BindGroupLayout, table: usize, blocks: usize) -> Self {
        let make = |label, size: usize, usage: BufferUsages| {
            let (size, usage) = (size as u64, usage | BufferUsages::COPY_DST);
            device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
        };
        let table = make("table", table, BufferUsages::STORAGE);
        let blocks = make("blocks", blocks, BufferUsages::UNIFORM);
        let block = BufferBinding { buffer: &blocks, offset: 0, size: NonZeroU64::new(BLOCK as u64) };
        let entries = [
            BindGroupEntry { binding: 0, resource: table.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: table.as_entire_binding() },
            BindGroupEntry { binding: 2, resource: BindingResource::Buffer(block) },
        ];
        let group = device.create_bind_group(&BindGroupDescriptor { label: Some("tables"), layout, entries: &entries });
        Self { table, blocks, group }
    }
    pub fn take(&mut self, (device, queue): (&Device, &Queue), layout: &BindGroupLayout, table: &[u8], blocks: &[u8]) {
        if self.table.size() < table.len() as u64 || self.blocks.size() < blocks.len() as u64 {
            let more = |old: &Buffer, now: usize| now.next_power_of_two().max(old.size() as usize);
            *self = Self::new(device, layout, more(&self.table, table.len()), more(&self.blocks, blocks.len()));
        }
        queue.write_buffer(&self.table, 0, table);
        if !blocks.is_empty() {
            queue.write_buffer(&self.blocks, 0, blocks);
        }
    }
}

fn entry(binding: u32, ty: BufferBindingType, has_dynamic_offset: bool) -> BindGroupLayoutEntry {
    let ty = BindingType::Buffer { ty, has_dynamic_offset, min_binding_size: None };
    BindGroupLayoutEntry { binding, visibility: ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, ty, count: None }
}
