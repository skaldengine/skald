//! Daten beim Laden auf die Karte bringen: Einmal-Befehle, auf die der Aufrufer wartet.
use super::{Buffer, Gpu, Image, Use};
use crate::cmd::transition;
use anyhow::Result;
use ash::vk;
use gpu_allocator::MemoryLocation;

impl Gpu {
    /// GPU-Buffer mit Startinhalt.
    pub fn buffer_with<T: bytemuck::NoUninit>(&self, name: &str, data: &[T]) -> Result<Buffer> {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let b = self.gpu_buffer(name, bytes.len() as u64)?;
        if bytes.is_empty() {
            return Ok(b);
        }
        let mut s = self.buffer("staging", bytes.len() as u64, MemoryLocation::CpuToGpu)?;
        s.mapped()[..bytes.len()].copy_from_slice(bytes);
        self.immediate(|d, c| unsafe {
            d.cmd_copy_buffer(
                c,
                s.raw,
                b.raw,
                &[vk::BufferCopy { src_offset: 0, dst_offset: 0, size: bytes.len() as u64 }],
            )
        })?;
        self.destroy_buffer(s);
        Ok(b)
    }

    /// Bild mit fertigen Mip-Daten füllen (auch BC-komprimiert). `regions`: (Mip, Offset in `data`).
    pub fn fill_image(&self, img: &Image, data: &[u8], offsets: &[u64]) -> Result<()> {
        let mut s = self.buffer("staging", data.len() as u64, MemoryLocation::CpuToGpu)?;
        s.mapped()[..data.len()].copy_from_slice(data);
        let regions: Vec<_> = offsets
            .iter()
            .enumerate()
            .map(|(m, o)| {
                vk::BufferImageCopy::default()
                    .buffer_offset(*o)
                    .image_subresource(vk::ImageSubresourceLayers {
                        aspect_mask: img.aspect,
                        mip_level: m as u32,
                        base_array_layer: 0,
                        layer_count: 1,
                    })
                    .image_extent(vk::Extent3D {
                        width: (img.size[0] >> m).max(1),
                        height: (img.size[1] >> m).max(1),
                        depth: (img.size[2] >> m).max(1),
                    })
            })
            .collect();
        self.immediate(|d, c| unsafe {
            transition(d, c, img, Use::CopyDst);
            d.cmd_copy_buffer_to_image(c, s.raw, img.raw, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &regions);
            transition(d, c, img, Use::Sampled);
        })?;
        self.destroy_buffer(s);
        Ok(())
    }

    /// Einmal-Befehle sofort ausführen und warten. Nur zum Laden gedacht.
    pub fn immediate(&self, f: impl FnOnce(&ash::Device, vk::CommandBuffer)) -> Result<()> {
        let begin = std::time::Instant::now();
        let pool = self.imm_pool.lock();
        unsafe {
            let d = &self.dev;
            let c = d.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default().command_pool(*pool).command_buffer_count(1),
            )?[0];
            d.begin_command_buffer(
                c,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            d.cmd_bind_descriptor_sets(c, vk::PipelineBindPoint::COMPUTE, self.layout, 0, &[self.set], &[]);
            self.step(c, "upload");
            f(d, c);
            let mb = [vk::MemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
                // Auch die CPU liest danach mit. `ALL_COMMANDS` meint sie nicht mit
                .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS | vk::PipelineStageFlags2::HOST)
                .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)];
            d.cmd_pipeline_barrier2(c, &vk::DependencyInfo::default().memory_barriers(&mb));
            d.end_command_buffer(c)?;
            let fence = d.create_fence(&Default::default(), None)?;
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(c)];
            {
                let _q = self.queue_lock.lock();
                d.queue_submit2(self.queue, &[vk::SubmitInfo2::default().command_buffer_infos(&ci)], fence)?;
            }
            self.told(d.wait_for_fences(&[fence], true, u64::MAX))?;
            d.destroy_fence(fence, None);
            d.free_command_buffers(*pool, &[c]);
        }
        crate::mark("waiting for one-time commands", "upload outside of the loader", begin, 0);
        Ok(())
    }
}
