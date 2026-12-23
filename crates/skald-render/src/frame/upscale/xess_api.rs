//! Intel XeSS 3.0 für Vulkan, von Hand nach den öffentlichen Kopfdateien xess.h und xess_vk.h gebunden.
use super::dll::functions;
use skald_gpu::{Image, vk};
use std::ffi::{c_char, c_void};

pub type Handle = *mut c_void;

functions!(Api {
    version = b"xessGetVersion": fn(*mut [u16; 4]) -> i32,
    instance_ext = b"xessVKGetRequiredInstanceExtensions": fn(*mut u32, *mut *const *const c_char, *mut u32) -> i32,
    device_ext = b"xessVKGetRequiredDeviceExtensions":
        fn(vk::Instance, vk::PhysicalDevice, *mut u32, *mut *const *const c_char) -> i32,
    device_features = b"xessVKGetRequiredDeviceFeatures":
        fn(vk::Instance, vk::PhysicalDevice, *mut *mut c_void) -> i32,
    create = b"xessVKCreateContext": fn(vk::Instance, vk::PhysicalDevice, vk::Device, *mut Handle) -> i32,
    build = b"xessVKBuildPipelines": fn(Handle, vk::PipelineCache, bool, u32) -> i32,
    init = b"xessVKInit": fn(Handle, *const InitParams) -> i32,
    execute = b"xessVKExecute": fn(Handle, vk::CommandBuffer, *const ExecParams) -> i32,
    range = b"xessGetOptimalInputResolution":
        fn(Handle, *const [u32; 2], i32, *mut [u32; 2], *mut [u32; 2], *mut [u32; 2]) -> i32,
    velocity = b"xessSetVelocityScale": fn(Handle, f32, f32) -> i32,
    destroy = b"xessDestroyContext": fn(Handle) -> i32,
});

/// Tiefe umgekehrt, Maske, Belichtung misst es selbst
pub const FLAGS: u32 = 1 << 1 | 1 << 3 | 1 << 8;
/// Von scharf nach schnell: 1,0 / 1,3 / 1,5 / 1,7 / 2,0 / 2,3 / 3,0
pub const QUALITY: [i32; 7] = [106, 105, 104, 103, 102, 101, 100];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct View {
    view: vk::ImageView,
    image: vk::Image,
    range: vk::ImageSubresourceRange,
    format: vk::Format,
    w: u32,
    h: u32,
}
impl View {
    pub fn of(i: &Image) -> Self {
        let range =
            vk::ImageSubresourceRange { aspect_mask: i.aspect, level_count: 1, layer_count: 1, ..Default::default() };
        Self { view: i.view, image: i.raw, range, format: i.format, w: i.w(), h: i.h() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct InitParams {
    pub out: [u32; 2],
    pub quality: i32,
    pub flags: u32,
    pub nodes: [u32; 2],
    pub buffer_heap: vk::DeviceMemory,
    pub buffer_offset: u64,
    pub texture_heap: vk::DeviceMemory,
    pub texture_offset: u64,
    pub cache: vk::PipelineCache,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ExecParams {
    pub color: View,
    pub motion: View,
    pub depth: View,
    pub exposure: View,
    pub mask: View,
    pub out: View,
    pub jitter: [f32; 2],
    pub exposure_scale: f32,
    pub reset: u32,
    pub size: [u32; 2],
    /// Linke obere Ecken in Farbe, Bewegung, Tiefe, Maske, (frei), Ausgabe
    pub base: [[u32; 2]; 6],
}

pub fn text(code: i32) -> &'static str {
    match code {
        -1 => "this graphics card is not supported",
        -2 => "this graphics driver is not supported, update it",
        -3 => "it was not initialised",
        -4 => "it was given an invalid argument",
        -5 => "graphics memory is full",
        -6 => "a Vulkan call failed",
        -7 => "not implemented",
        -8 => "invalid context",
        -9 => "it is still busy",
        -10 => "not supported in this configuration",
        -11 => "a library it needs cannot be loaded",
        -12 => "wrong order of calls",
        _ => "unknown error",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};
    /// Mit den echten Kopfdateien übersetzt und verglichen, siehe docs/en/upscaling.md
    #[test]
    fn layout_as_in_the_headers() {
        assert_eq!(size_of::<View>(), 48);
        assert_eq!(size_of::<InitParams>(), 64);
        assert_eq!(size_of::<ExecParams>(), 360);
        assert_eq!(offset_of!(ExecParams, jitter), 288);
        assert_eq!(offset_of!(ExecParams, base), 312);
        assert_eq!(offset_of!(InitParams, buffer_heap), 24);
    }
}
