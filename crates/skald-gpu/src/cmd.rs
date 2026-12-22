use crate::device::*;
use anyhow::Result;
use ash::vk;
use std::sync::{Arc, atomic::Ordering};

pub(crate) unsafe fn transition(d: &ash::Device, c: vk::CommandBuffer, img: &Image, to: Use) {
    let from = Use::from(img.state.load(Ordering::Relaxed));
    if from == to && !to.writes() {
        return;
    }
    let (ol, os, oa) = from.info();
    let (nl, ns, na) = to.info();
    let b = [vk::ImageMemoryBarrier2::default()
        .src_stage_mask(os)
        .src_access_mask(if from.writes() { oa } else { vk::AccessFlags2::NONE })
        .dst_stage_mask(ns)
        .dst_access_mask(na)
        .old_layout(ol)
        .new_layout(nl)
        .image(img.raw)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: img.aspect,
            base_mip_level: 0,
            level_count: vk::REMAINING_MIP_LEVELS,
            base_array_layer: 0,
            layer_count: vk::REMAINING_ARRAY_LAYERS,
        })];
    unsafe { d.cmd_pipeline_barrier2(c, &vk::DependencyInfo::default().image_memory_barriers(&b)) };
    img.state.store(to as u32, Ordering::Relaxed);
}

/// Befehle eines Frames. Bild-Übergänge laufen über [`Cmd::using`].
pub struct Cmd {
    pub gpu: Arc<Gpu>,
    pub raw: vk::CommandBuffer,
    pub(crate) idx: usize,
    queries: vk::QueryPool,
    next_query: u32,
    ring: (u64, *mut u8, u64),
    scopes: Vec<(String, u32, u32)>,
}

pub struct Attach<'a> {
    pub img: &'a Image,
    pub clear: Option<[f32; 4]>,
}

impl Gpu {
    pub fn begin(self: &Arc<Self>) -> Result<Cmd> {
        let idx = self.begin_frame_data()?;
        let mut f = self.frames[idx].lock();
        let (raw, queries) = (f.cmd, f.queries);
        let ring = (f.ring.addr, f.ring.mapped().as_mut_ptr(), f.ring.size);
        drop(f);
        unsafe {
            self.dev.begin_command_buffer(
                raw,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            for bp in [vk::PipelineBindPoint::COMPUTE, vk::PipelineBindPoint::GRAPHICS] {
                self.dev.cmd_bind_descriptor_sets(raw, bp, self.layout, 0, &[self.set], &[]);
            }
        }
        Ok(Cmd { gpu: self.clone(), raw, idx, queries, next_query: 0, ring, scopes: vec![] })
    }

    /// Schickt den Frame ab. Mit Swapchain wird danach angezeigt. Rückgabe: Fenster muss neu angelegt werden.
    pub fn submit(&self, mut cmd: Cmd, present: Option<(&crate::Swapchain, u32)>) -> Result<bool> {
        unsafe {
            self.dev.end_command_buffer(cmd.raw)?;
            let mut f = self.frames[cmd.idx].lock();
            let value = self.submitted.fetch_add(1, Ordering::Relaxed) + 1;
            f.value = value;
            f.scopes = std::mem::take(&mut cmd.scopes);
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(cmd.raw)];
            let mut waits = vec![];
            let mut sigs = vec![
                vk::SemaphoreSubmitInfo::default()
                    .semaphore(self.timeline)
                    .value(value)
                    .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS),
            ];
            if let Some((sc, i)) = present {
                waits.push(vk::SemaphoreSubmitInfo::default().semaphore(f.acquire).stage_mask(
                    vk::PipelineStageFlags2::ALL_TRANSFER | vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
                ));
                sigs.push(
                    vk::SemaphoreSubmitInfo::default()
                        .semaphore(sc.done[i as usize])
                        .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS),
                );
            }
            let _q = self.queue_lock.lock();
            self.dev.queue_submit2(
                self.queue,
                &[vk::SubmitInfo2::default()
                    .command_buffer_infos(&ci)
                    .wait_semaphore_infos(&waits)
                    .signal_semaphore_infos(&sigs)],
                vk::Fence::null(),
            )?;
            self.frame.fetch_add(1, Ordering::Relaxed);
            let mut stale = false;
            if let Some((sc, i)) = present {
                stale = match sc.loader.queue_present(
                    self.queue,
                    &vk::PresentInfoKHR::default()
                        .wait_semaphores(&[sc.done[i as usize]])
                        .swapchains(&[sc.raw])
                        .image_indices(&[i]),
                ) {
                    Ok(sub) => sub,
                    Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::SUBOPTIMAL_KHR) => true,
                    Err(e) => return Err(e.into()),
                };
            }
            Ok(stale)
        }
    }
    /// Blockiert, bis alles bisher Abgeschickte fertig ist.
    pub fn wait_submitted(&self) -> Result<()> {
        let v = self.submitted.load(Ordering::Relaxed);
        unsafe {
            Ok(self.dev.wait_semaphores(
                &vk::SemaphoreWaitInfo::default().semaphores(&[self.timeline]).values(&[v]),
                u64::MAX,
            )?)
        }
    }
    pub fn frame_index(&self) -> u64 {
        self.frame.load(Ordering::Relaxed)
    }
}

impl Cmd {
    /// Daten nur für diesen Frame, Rückgabe ist die GPU-Adresse.
    pub fn data<T: bytemuck::NoUninit>(&self, d: &[T]) -> u64 {
        let b: &[u8] = bytemuck::cast_slice(d);
        let size = (b.len() as u64).next_multiple_of(64);
        let at = self.gpu.ring_pos.fetch_add(size, Ordering::Relaxed);
        assert!(at + size <= self.ring.2, "the memory for one frame is full");
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), self.ring.1.add(at as usize), b.len()) };
        self.ring.0 + at
    }
    /// Quelle für Kopierbefehle aus dem Frame-Speicher.
    pub fn upload<T: bytemuck::NoUninit>(&self, dst: &Buffer, offset: u64, d: &[T]) {
        if d.is_empty() {
            return;
        }
        let addr = self.data(d);
        let src = self.gpu.frames[self.idx].lock().ring.raw;
        let size = std::mem::size_of_val(d) as u64;
        unsafe {
            self.gpu.dev.cmd_copy_buffer(
                self.raw,
                src,
                dst.raw,
                &[vk::BufferCopy { src_offset: addr - self.ring.0, dst_offset: offset, size }],
            )
        };
    }
    /// Unkomprimiertes Bild aus dem Frame-Speicher füllen.
    pub fn fill_image(&self, dst: &Image, d: &[u8]) {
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
            .image_extent(vk::Extent3D { width: dst.w(), height: dst.h(), depth: 1 });
        unsafe {
            self.gpu.dev.cmd_copy_buffer_to_image(self.raw, src, dst.raw, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[r])
        }
    }
    pub fn using(&self, img: &Image, to: Use) -> &Self {
        unsafe { transition(&self.gpu.dev, self.raw, img, to) };
        self
    }
    pub fn sampled(&self, imgs: &[&Image]) -> &Self {
        for i in imgs {
            self.using(i, if i.aspect == vk::ImageAspectFlags::DEPTH { Use::DepthRead } else { Use::Sampled });
        }
        self
    }
    pub fn storage(&self, imgs: &[&Image]) -> &Self {
        for i in imgs {
            self.using(i, Use::Storage);
        }
        self
    }
    /// Inhalt darf verworfen werden.
    pub fn discard(&self, img: &Image) {
        img.state.store(Use::Undefined as u32, Ordering::Relaxed);
    }
    /// Buffer-Barriere: alles bisher Geschriebene wird für alle folgenden Schritte sichtbar.
    pub fn barrier(&self) -> &Self {
        use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
        let st = S::COMPUTE_SHADER
            | S::ALL_TRANSFER
            | S::PRE_RASTERIZATION_SHADERS
            | S::FRAGMENT_SHADER
            | S::ACCELERATION_STRUCTURE_BUILD_KHR;
        let b = [vk::MemoryBarrier2::default()
            .src_stage_mask(st)
            .src_access_mask(A::SHADER_STORAGE_WRITE | A::TRANSFER_WRITE | A::ACCELERATION_STRUCTURE_WRITE_KHR)
            .dst_stage_mask(st | S::DRAW_INDIRECT | S::INDEX_INPUT)
            .dst_access_mask(
                A::SHADER_READ
                    | A::SHADER_WRITE
                    | A::TRANSFER_READ
                    | A::TRANSFER_WRITE
                    | A::INDIRECT_COMMAND_READ
                    | A::INDEX_READ
                    | A::ACCELERATION_STRUCTURE_READ_KHR
                    | A::ACCELERATION_STRUCTURE_WRITE_KHR,
            )];
        unsafe { self.gpu.dev.cmd_pipeline_barrier2(self.raw, &vk::DependencyInfo::default().memory_barriers(&b)) };
        self
    }
    pub fn fill(&self, b: &Buffer, offset: u64, size: u64, v: u32) {
        unsafe { self.gpu.dev.cmd_fill_buffer(self.raw, b.raw, offset, size, v) }
    }
    fn push<P: bytemuck::NoUninit>(&self, p: &P) {
        let b = bytemuck::bytes_of(p);
        assert!(b.len() <= 128);
        unsafe { self.gpu.dev.cmd_push_constants(self.raw, self.gpu.layout, vk::ShaderStageFlags::ALL, 0, b) };
    }
    pub fn dispatch<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, g: [u32; 3]) {
        self.push(p);
        unsafe {
            self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::COMPUTE, pipe);
            self.gpu.dev.cmd_dispatch(self.raw, g[0], g[1], g[2]);
        }
    }
    /// Dispatch über eine Pixelfläche mit 8×8-Gruppen.
    pub fn dispatch_px<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, w: u32, h: u32) {
        self.dispatch(pipe, p, [w.div_ceil(8), h.div_ceil(8), 1]);
    }
    pub fn dispatch_indirect<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, b: &Buffer, offset: u64) {
        self.push(p);
        unsafe {
            self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::COMPUTE, pipe);
            self.gpu.dev.cmd_dispatch_indirect(self.raw, b.raw, offset);
        }
    }
    pub fn render(&self, colors: &[Attach], depth: Option<Attach>, f: impl FnOnce(&Self)) {
        let first = colors.first().or(depth.as_ref()).unwrap().img;
        let (w, h) = (first.w(), first.h());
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
            d.cmd_begin_rendering(self.raw, &ri);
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
    pub fn bind<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P) {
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
        unsafe { self.gpu.mesh.cmd_draw_mesh_tasks_indirect(self.raw, b.raw, offset, 1, 12) }
    }
    pub fn blit(&self, src: &Image, dst: &Image) {
        self.using(src, Use::CopySrc);
        self.using(dst, Use::CopyDst);
        let sub = |i: &Image| vk::ImageSubresourceLayers {
            aspect_mask: i.aspect,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        let ext = |i: &Image| [vk::Offset3D::default(), vk::Offset3D { x: i.w() as i32, y: i.h() as i32, z: 1 }];
        unsafe {
            self.gpu.dev.cmd_blit_image(
                self.raw,
                src.raw,
                vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                dst.raw,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[vk::ImageBlit {
                    src_subresource: sub(src),
                    src_offsets: ext(src),
                    dst_subresource: sub(dst),
                    dst_offsets: ext(dst),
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
            self.gpu.dev.cmd_copy_image_to_buffer(self.raw, img.raw, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, b.raw, &[r])
        }
    }
    pub fn copy_buffer(&self, a: &Buffer, ao: u64, b: &Buffer, bo: u64, size: u64) {
        unsafe {
            self.gpu.dev.cmd_copy_buffer(
                self.raw,
                a.raw,
                b.raw,
                &[vk::BufferCopy { src_offset: ao, dst_offset: bo, size }],
            )
        }
    }
    /// GPU-Zeit eines Abschnitts messen.
    pub fn scope<R>(&mut self, name: &str, f: impl FnOnce(&mut Self) -> R) -> R {
        let q = self.next_query;
        self.next_query += 2;
        let on = q + 1 < 256;
        unsafe {
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q);
            }
            let r = f(self);
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q + 1);
                self.scopes.push((name.to_string(), q, q + 1));
            }
            r
        }
    }
}
