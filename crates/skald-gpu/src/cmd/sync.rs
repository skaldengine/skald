//! Reihenfolge auf der Karte: Bild-Übergänge und Barrieren.
use super::Cmd;
use crate::{
    Image, Use,
    device::{building, shaders},
};
use ash::vk;
use std::sync::atomic::Ordering;

/// Was eine Warteschlange, die nur rechnet, in Barrieren nennen darf
pub(crate) const SIDE: vk::PipelineStageFlags2 = vk::PipelineStageFlags2::from_raw(
    vk::PipelineStageFlags2::COMPUTE_SHADER.as_raw()
        | vk::PipelineStageFlags2::RAY_TRACING_SHADER_KHR.as_raw()
        | vk::PipelineStageFlags2::ALL_TRANSFER.as_raw()
        | vk::PipelineStageFlags2::ACCELERATION_STRUCTURE_BUILD_KHR.as_raw()
        | vk::PipelineStageFlags2::DRAW_INDIRECT.as_raw()
        | vk::PipelineStageFlags2::ALL_COMMANDS.as_raw(),
);
pub(crate) const ANY: vk::PipelineStageFlags2 = vk::PipelineStageFlags2::from_raw(!0);

pub(crate) unsafe fn transition(d: &ash::Device, c: vk::CommandBuffer, img: &Image, to: Use) {
    unsafe { transition_on(d, c, img, to, ANY) }
}
/// `can`: Stufen, die die Warteschlange kennt
pub(crate) unsafe fn transition_on(
    d: &ash::Device,
    c: vk::CommandBuffer,
    img: &Image,
    to: Use,
    can: vk::PipelineStageFlags2,
) {
    if let Some(b) = change(img, to, can) {
        unsafe { d.cmd_pipeline_barrier2(c, &vk::DependencyInfo::default().image_memory_barriers(&[b])) };
    }
}
/// Der Übergang eines Bildes in seinen neuen Zustand, `None`: Es ist nichts zu tun
pub(crate) fn change(img: &Image, to: Use, can: vk::PipelineStageFlags2) -> Option<vk::ImageMemoryBarrier2<'static>> {
    let from = Use::from(img.state.load(Ordering::Relaxed));
    if from == to && !to.writes() {
        return None;
    }
    img.state.store(to as u32, Ordering::Relaxed);
    let (ol, os, oa) = from.info();
    let (nl, ns, na) = to.info();
    let b = vk::ImageMemoryBarrier2::default()
        .src_stage_mask(os & can)
        .src_access_mask(if from.writes() { oa } else { vk::AccessFlags2::NONE })
        .dst_stage_mask(ns & can)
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
        });
    Some(b)
}

/// Barrieren ohne Arbeit dazwischen gelten alle zur selben Zeit. Sie sammeln sich hier und werden ein einziger Befehl:
/// Jeder einzelne kostet den Treiber einige Mikrosekunden und lässt die Karte noch einmal warten.
#[derive(Default)]
pub(crate) struct Due {
    pub images: Vec<vk::ImageMemoryBarrier2<'static>>,
    pub memory: Option<vk::MemoryBarrier2<'static>>,
}
impl Due {
    pub fn add(&mut self, b: vk::ImageMemoryBarrier2<'static>) {
        match self.images.iter_mut().find(|o| o.image == b.image) {
            // Den Zustand dazwischen sah niemand
            Some(o) => {
                (o.new_layout, o.dst_stage_mask, o.dst_access_mask) =
                    (b.new_layout, b.dst_stage_mask, b.dst_access_mask)
            }
            None => self.images.push(b),
        }
    }
}

pub(crate) fn everything(on_side: bool) -> vk::MemoryBarrier2<'static> {
    use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
    let can = if on_side { SIDE } else { ANY };
    let (build, reads, writes) = building();
    let st = shaders() | S::ALL_TRANSFER | build;
    vk::MemoryBarrier2::default()
        .src_stage_mask(st & can)
        // Nicht SHADER_STORAGE_WRITE: Damit räumt der Treiber von Intel nicht aus, was über Zeiger geschrieben wurde,
        // und der nächste Schritt liest manchmal Altes
        .src_access_mask(A::MEMORY_WRITE)
        .dst_stage_mask((st | S::DRAW_INDIRECT | S::INDEX_INPUT) & can)
        .dst_access_mask(
            A::SHADER_READ
                | A::SHADER_WRITE
                | A::TRANSFER_READ
                | A::TRANSFER_WRITE
                | A::INDIRECT_COMMAND_READ
                | if on_side { A::NONE } else { A::INDEX_READ }
                | reads
                | writes,
        )
}

impl Cmd {
    fn can(&self) -> vk::PipelineStageFlags2 {
        if self.on_side { SIDE } else { ANY }
    }
    pub fn using(&self, img: &Image, to: Use) -> &Self {
        if let Some(b) = change(img, to, self.can()) {
            self.due.borrow_mut().add(b);
        }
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
    /// Vor dem ersten Schreiben in Bilder, die sich ihren Speicher mit anderen teilen, siehe [`crate::Gpu::images_in_turn`]:
    /// Darin steht noch, was die anderen hinterließen. Der nächste Übergang wartet, bis die fertig sind
    pub fn anew(&self, imgs: &[&Image]) -> &Self {
        imgs.iter().for_each(|i| self.discard(i));
        self
    }
    /// Buffer-Barriere: alles bisher Geschriebene wird für alle folgenden Schritte sichtbar.
    pub fn barrier(&self) -> &Self {
        self.due.borrow_mut().memory = Some(everything(self.on_side));
        self
    }
    /// Alles Geschriebene auch für die CPU sichtbar machen: Zähler und Messungen liest sie, sobald das Bild fertig ist
    pub(super) fn to_cpu(&self) {
        use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
        let mut d = self.due.borrow_mut();
        let b = d.memory.unwrap_or_default();
        d.memory = Some(
            b.src_stage_mask(b.src_stage_mask | S::ALL_COMMANDS)
                .src_access_mask(b.src_access_mask | A::MEMORY_WRITE)
                .dst_stage_mask(b.dst_stage_mask | S::HOST)
                .dst_access_mask(b.dst_access_mask | A::HOST_READ),
        );
    }
    /// Was an Barrieren aussteht, in den Befehlspuffer schreiben: vor jeder Arbeit und an seinem Ende
    pub(super) fn settle(&self) {
        let mut d = self.due.borrow_mut();
        if d.images.is_empty() && d.memory.is_none() {
            return;
        }
        let info = vk::DependencyInfo::default().image_memory_barriers(&d.images).memory_barriers(d.memory.as_slice());
        unsafe { self.gpu.dev.cmd_pipeline_barrier2(self.raw, &info) };
        d.images.clear();
        d.memory = None;
    }
}
