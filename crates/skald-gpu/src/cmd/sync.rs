//! Reihenfolge auf der Karte: Bild-Übergänge und Barrieren.
use super::Cmd;
use crate::{Image, Use};
use ash::vk;
use std::sync::atomic::Ordering;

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

impl Cmd {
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
}
