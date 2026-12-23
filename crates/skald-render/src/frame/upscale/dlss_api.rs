//! NVIDIA Streamline 2.14 für Vulkan, von Hand nach den öffentlichen, frei lizenzierten Kopfdateien (sl*.h) gebunden.
//! Jede Struktur beginnt mit einem Zeiger auf die nächste, einer Kennung und einer Version.
use super::dll::functions;
use skald_gpu::{Image, Use, vk};
use std::ffi::{CStr, c_char, c_void};

pub type Token = *mut c_void;
pub const DLSS: u32 = 0;
pub const SDK: u64 = 2 << 48 | 14 << 32 | 16 << 16 | 0xfedc;

functions!(Api {
    init = b"slInit": fn(*const Preferences, u64) -> i32,
    requirements = b"slGetFeatureRequirements": fn(u32, *mut Requirements) -> i32,
    supported = b"slIsFeatureSupported": fn(u32, *const Adapter) -> i32,
    vulkan = b"slSetVulkanInfo": fn(*const VulkanInfo) -> i32,
    function = b"slGetFeatureFunction": fn(u32, *const c_char, *mut *mut c_void) -> i32,
    token = b"slGetNewFrameToken": fn(*mut Token, *const u32) -> i32,
    constants = b"slSetConstants": fn(*const Constants, Token, *const Viewport) -> i32,
    tags = b"slSetTagForFrame": fn(Token, *const Viewport, *const Tag, u32, vk::CommandBuffer) -> i32,
    evaluate = b"slEvaluateFeature": fn(u32, Token, *const *const Base, u32, vk::CommandBuffer) -> i32,
    free = b"slFreeResources": fn(u32, *const Viewport) -> i32,
    device_proc = b"vkGetDeviceProcAddr":
        fn(vk::Device, *const c_char) -> *const c_void,
});
pub type SetOptions = unsafe extern "C" fn(*const Viewport, *const Options) -> i32;

type Id = (u32, u16, u16, [u8; 8]);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Base {
    pub next: *const Base,
    id: (u32, u16, u16, [u8; 8]),
    version: usize,
}
const fn base(id: Id, version: usize) -> Base {
    Base { next: std::ptr::null(), id, version }
}
/// Struktur mit Kennung und Vorgaben
macro_rules! structs {
    ($($(#[$m:meta])* $t:ident $id:expr, $v:literal { $($n:ident: $ty:ty = $d:expr),* $(,)? })*) => {$(
        $(#[$m])* #[repr(C)] pub struct $t { pub base: Base, $(pub $n: $ty),* }
        impl Default for $t { fn default() -> Self { Self { base: base($id, $v), $($n: $d),* } } }
    )*};
}
const NONE: *const c_void = std::ptr::null();
const NO: f32 = f32::MAX;
structs! {
    Preferences (0x1ca10965, 0xbf8e, 0x432b, [0x8d, 0xa1, 0x67, 0x16, 0xd8, 0x79, 0xfb, 0x14]), 1 {
        console: bool = false, log_level: u32 = 0, plugins: *const *const u16 = std::ptr::null(), plugin_count: u32 = 0,
        logs: *const u16 = std::ptr::null(), allocate: *const c_void = NONE, release: *const c_void = NONE,
        message: Option<unsafe extern "C" fn(u32, *const c_char)> = None,
        // Zustände stellen wir selbst wieder her, Fensterfunktionen reichen wir durch, Bilder gelten je Rahmen.
        // Nachladen aus dem Internet bleibt aus
        flags: u64 = 1 | 4 | 128,
        features: *const u32 = &DLSS, feature_count: u32 = 1, app: u32 = 0, engine: u32 = 0,
        engine_version: *const c_char = c"1".as_ptr(),
        project: *const c_char = c"5b0f6f0e-6d1c-4a53-9f0b-3c8d1f7a2e64".as_ptr(), api: u32 = 2,
    }
    Requirements (0x66714097, 0xac6d, 0x4bc6, [0x89, 0x15, 0x1e, 0x0f, 0x55, 0xa6, 0xb6, 0x1f]), 2 {
        flags: u32 = 0, threads: u32 = 0, viewports: u32 = 0, tag_count: u32 = 0, tags: *const u32 = std::ptr::null(),
        os: [[u32; 3]; 2] = [[0; 3]; 2], driver: [[u32; 3]; 2] = [[0; 3]; 2],
        compute_queues: u32 = 0, graphics_queues: u32 = 0,
        device_count: u32 = 0, device: *const *const c_char = std::ptr::null(),
        instance_count: u32 = 0, instance: *const *const c_char = std::ptr::null(),
        v12_count: u32 = 0, v12: *const *const c_char = std::ptr::null(),
        v13_count: u32 = 0, v13: *const *const c_char = std::ptr::null(), flow_queues: u32 = 0,
    }
    Adapter (0x0677315f, 0xa746, 0x4492, [0x9f, 0x42, 0xcb, 0x61, 0x42, 0xc9, 0xc3, 0xd4]), 1 {
        luid: *const u8 = std::ptr::null(), luid_size: u32 = 0, phys: vk::PhysicalDevice = vk::PhysicalDevice::null(),
    }
    VulkanInfo (0x0eed6fd5, 0x82cd, 0x43a9, [0xbd, 0xb5, 0x47, 0xa5, 0xba, 0x2f, 0x45, 0xd6]), 3 {
        device: vk::Device = vk::Device::null(), instance: vk::Instance = vk::Instance::null(),
        phys: vk::PhysicalDevice = vk::PhysicalDevice::null(),
        // Je Familie: ab welcher Nummer die Warteschlangen von Streamline liegen, und die Familie
        compute: [u32; 2] = [0; 2], graphics: [u32; 2] = [0; 2], flow: [u32; 2] = [0; 2], native_flow: bool = false,
        queue_flags: [u32; 3] = [0; 3],
    }
    Viewport (0x171b6435, 0x9b3c, 0x4fc8, [0x99, 0x94, 0xfb, 0xe5, 0x25, 0x69, 0xaa, 0xa4]), 1 { value: u32 = 0 }
    Resource (0x3a9d70cf, 0x2418, 0x4b72, [0x83, 0x91, 0x13, 0xf8, 0x72, 0x1c, 0x72, 0x61]), 1 {
        kind: u8 = 0, image: vk::Image = vk::Image::null(), memory: vk::DeviceMemory = vk::DeviceMemory::null(),
        view: vk::ImageView = vk::ImageView::null(), layout: u32 = 0, w: u32 = 0, h: u32 = 0, format: u32 = 0,
        mips: u32 = 1, layers: u32 = 1, address: u64 = 0, flags: u32 = 0, usage: u32 = 0, internal: [u16; 2] = [0; 2],
    }
    Tag (0x4c6a5aad, 0xb445, 0x496c, [0x87, 0xff, 0x1a, 0xf3, 0x84, 0x5b, 0xe6, 0x53]), 1 {
        resource: *const Resource = std::ptr::null(), kind: u32 = 0, life: u32 = 0,
        // Oben, links, Breite, Höhe
        extent: [u32; 4] = [0; 4],
    }
    Constants (0xdcd35ad7, 0x4e4a, 0x4bad, [0xa9, 0x0c, 0xe0, 0xc4, 0x9e, 0xb2, 0x3a, 0xfe]), 2 {
        view_to_clip: [f32; 16] = [0.0; 16], clip_to_view: [f32; 16] = [0.0; 16],
        clip_to_lens: [f32; 16] = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.],
        clip_to_prev: [f32; 16] = [0.0; 16], prev_to_clip: [f32; 16] = [0.0; 16],
        jitter: [f32; 2] = [0.0; 2], motion_scale: [f32; 2] = [1.0; 2], pinhole: [f32; 2] = [0.0; 2],
        pos: [f32; 3] = [0.0; 3], up: [f32; 3] = [0.0; 3], right: [f32; 3] = [0.0; 3], ahead: [f32; 3] = [0.0; 3],
        near: f32 = NO, far: f32 = NO, fov: f32 = NO, aspect: f32 = NO, no_motion: f32 = NO,
        inverted: u8 = 1, camera_motion: u8 = 1, motion_3d: u8 = 0, reset: u8 = 0, orthographic: u8 = 0,
        dilated: u8 = 0, jittered: u8 = 0, separation: f32 = 40.0,
    }
    Options (0x6ac826e4, 0x4c61, 0x4101, [0xa9, 0x2d, 0x63, 0x8d, 0x42, 0x10, 0x57, 0xb8]), 3 {
        mode: u32 = 0, w: u32 = u32::MAX, h: u32 = u32::MAX, sharpness: f32 = 0.0, pre_exposure: f32 = 1.0,
        exposure_scale: f32 = 1.0, hdr: u8 = 1, invert: [u8; 2] = [0; 2], presets: [u32; 6] = [0; 6],
        auto_exposure: u8 = 1, alpha: u8 = 0,
    }
}
/// Kennzahlen der Bilder: Tiefe, Bewegung, kleines Bild, großes Bild, Maske
pub const TAGS: [u32; 5] = [0, 1, 3, 4, 36];

impl Resource {
    pub fn of(i: &Image, to: Use) -> Self {
        let mut usage = vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_SRC;
        if to == Use::Storage {
            usage |= vk::ImageUsageFlags::STORAGE;
        }
        let layout = if to == Use::Storage { 1 } else { 5 }; // GENERAL, SHADER_READ_ONLY_OPTIMAL
        let format = i.format.as_raw() as u32;
        Self {
            image: i.raw,
            view: i.view,
            layout,
            w: i.w(),
            h: i.h(),
            format,
            usage: usage.as_raw(),
            ..Default::default()
        }
    }
}
/// Namen aus einer Liste, die Streamline gehört
pub unsafe fn names<'a>(n: u32, p: *const *const c_char) -> Vec<&'a CStr> {
    let all = if p.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(p, n as usize) } };
    all.iter().map(|p| unsafe { CStr::from_ptr(*p) }).collect()
}
pub fn text(code: i32) -> String {
    let t = match code {
        2 => "the graphics driver is too old",
        3 => "Windows is too old",
        6 | 7 => "it needs an NVIDIA RTX graphics card",
        8 => "its plugin files are missing (sl.common.dll, sl.dlss.dll, nvngx_dlss.dll)",
        15 => "NGX failed",
        _ => return format!("Streamline error {code}"),
    };
    t.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};
    /// Mit den echten Kopfdateien übersetzt und verglichen
    #[test]
    fn layout_as_in_the_headers() {
        assert_eq!(size_of::<Base>(), 32);
        let all = [
            size_of::<Preferences>(),
            size_of::<Requirements>(),
            size_of::<Adapter>(),
            size_of::<VulkanInfo>(),
            size_of::<Viewport>(),
            size_of::<Resource>(),
            size_of::<Tag>(),
            size_of::<Constants>(),
            size_of::<Options>(),
        ];
        assert_eq!(all, [144, 184, 56, 96, 40, 112, 64, 456, 88]);
        assert_eq!(offset_of!(Preferences, flags), 88);
        assert_eq!(offset_of!(Preferences, project), 128);
        assert_eq!(offset_of!(Requirements, device), 120);
        assert_eq!(offset_of!(VulkanInfo, queue_flags), 84);
        assert_eq!(offset_of!(Resource, layout), 64);
        assert_eq!(offset_of!(Tag, extent), 48);
        assert_eq!(offset_of!(Constants, inverted), 444);
        assert_eq!(offset_of!(Options, presets), 60);
        assert_eq!(offset_of!(Options, auto_exposure), 84);
    }
}
