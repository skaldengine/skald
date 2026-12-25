//! Wofür ein Bild gerade gebraucht wird und welche Vulkan-Zustände dazu gehören.
use ash::vk;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Strahlen-Shader dürfen in Barrieren nur vorkommen, wenn das Gerät sie eingerichtet hat
static RAYS: AtomicBool = AtomicBool::new(false);
pub(super) fn with_rays() {
    RAYS.store(true, Relaxed);
}
/// Dasselbe für alles, was mit der Raytracing-Welt zu tun hat
static WORLD: AtomicBool = AtomicBool::new(false);
pub(super) fn with_world() {
    WORLD.store(true, Relaxed);
}
/// Stufe und Zugriffe beim Bauen der Raytracing-Welt: gar keine, wenn die Karte keine Strahlen kennt
pub(crate) fn building() -> (vk::PipelineStageFlags2, vk::AccessFlags2, vk::AccessFlags2) {
    use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
    if !WORLD.load(Relaxed) {
        return Default::default();
    }
    let (read, write) = (A::ACCELERATION_STRUCTURE_READ_KHR, A::ACCELERATION_STRUCTURE_WRITE_KHR);
    (S::ACCELERATION_STRUCTURE_BUILD_KHR, read, write)
}
/// Stufen, in denen Shader Daten lesen und schreiben
pub(crate) fn shaders() -> vk::PipelineStageFlags2 {
    use vk::PipelineStageFlags2 as S;
    let all = S::COMPUTE_SHADER | S::FRAGMENT_SHADER | S::PRE_RASTERIZATION_SHADERS;
    if RAYS.load(Relaxed) { all | S::RAY_TRACING_SHADER_KHR } else { all }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Use {
    Undefined,
    Color,
    Depth,
    DepthRead,
    Sampled,
    Storage,
    CopySrc,
    CopyDst,
    Present,
}
impl Use {
    pub(crate) fn from(v: u32) -> Self {
        use Use::*;
        [Undefined, Color, Depth, DepthRead, Sampled, Storage, CopySrc, CopyDst, Present][v as usize]
    }
    pub(crate) fn info(self) -> (vk::ImageLayout, vk::PipelineStageFlags2, vk::AccessFlags2) {
        use vk::{AccessFlags2 as A, ImageLayout as L, PipelineStageFlags2 as S};
        let shaders = shaders();
        let ds = S::EARLY_FRAGMENT_TESTS | S::LATE_FRAGMENT_TESTS;
        match self {
            Use::Undefined => (L::UNDEFINED, S::ALL_COMMANDS, A::MEMORY_WRITE),
            Use::Color => (
                L::COLOR_ATTACHMENT_OPTIMAL,
                S::COLOR_ATTACHMENT_OUTPUT,
                A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE,
            ),
            Use::Depth => {
                (L::DEPTH_ATTACHMENT_OPTIMAL, ds, A::DEPTH_STENCIL_ATTACHMENT_READ | A::DEPTH_STENCIL_ATTACHMENT_WRITE)
            }
            Use::DepthRead => {
                (L::DEPTH_READ_ONLY_OPTIMAL, ds | shaders, A::DEPTH_STENCIL_ATTACHMENT_READ | A::SHADER_SAMPLED_READ)
            }
            Use::Sampled => (L::SHADER_READ_ONLY_OPTIMAL, shaders, A::SHADER_SAMPLED_READ),
            Use::Storage => {
                (L::GENERAL, shaders, A::SHADER_SAMPLED_READ | A::SHADER_STORAGE_READ | A::SHADER_STORAGE_WRITE)
            }
            Use::CopySrc => (L::TRANSFER_SRC_OPTIMAL, S::ALL_TRANSFER, A::TRANSFER_READ),
            Use::CopyDst => (L::TRANSFER_DST_OPTIMAL, S::ALL_TRANSFER, A::TRANSFER_WRITE),
            Use::Present => (L::PRESENT_SRC_KHR, S::ALL_COMMANDS, A::NONE),
        }
    }
    pub(crate) fn writes(self) -> bool {
        matches!(self, Use::Color | Use::Depth | Use::Storage | Use::CopyDst | Use::Undefined)
    }
}
