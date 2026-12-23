//! NVIDIA DLSS über Streamline. UNGEPRÜFT: Nach der Anleitung gebaut, aber nie auf einer NVIDIA-Karte gelaufen.
//! Jeder Fehler endet beim eigenen Verfahren. Dateien: sl.interposer.dll und ihre Zusätze, siehe dll.rs
use super::{
    super::{Ctx, Targets},
    Upscaler, dll,
    dlss_api::*,
};
use anyhow::{Result, ensure};
use skald_gpu::{Cmd, Gpu, Guest, Use, vk};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    os::raw::c_uint,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct DlssLib {
    api: Api,
    pub version: String,
    pub refused: Option<String>,
    need: Requirements,
    _lib: libloading::Library,
}
// Die Zeiger darin gehören der Bibliothek und ändern sich nicht mehr
unsafe impl Send for DlssLib {}
unsafe impl Sync for DlssLib {}

fn check(what: &str, code: i32) -> Result<()> {
    ensure!(code == 0, "DLSS cannot {what}: {}.", text(code));
    Ok(())
}
unsafe extern "C" fn message(kind: c_uint, t: *const c_char) {
    let t = unsafe { CStr::from_ptr(t) }.to_string_lossy();
    match kind {
        0 => log::debug!("Streamline: {}", t.trim_end()),
        _ => log::warn!("Streamline: {}", t.trim_end()),
    }
}
fn wide(p: &Path) -> Vec<u16> {
    p.to_string_lossy().encode_utf16().chain([0]).collect()
}
impl DlssLib {
    pub fn load(dirs: &[PathBuf]) -> Result<Self> {
        let (lib, file) = dll::open(dirs, "sl.interposer.dll")?;
        let api = Api::of(&lib)?;
        let dir = wide(file.parent().unwrap_or(Path::new(".")));
        let plugins = [dir.as_ptr()];
        let p =
            Preferences { plugins: plugins.as_ptr(), plugin_count: 1, message: Some(message), ..Default::default() };
        check("start", unsafe { (api.init)(&p, SDK) })?;
        let mut need = Requirements::default();
        check("tell what it needs", unsafe { (api.requirements)(DLSS, &mut need) })?;
        Ok(Self { api, version: "Streamline 2".into(), refused: None, need, _lib: lib })
    }
}
/// Fähigkeiten nach Namen anschalten. Rückgabe: Namen, die wir nicht kennen
macro_rules! switch {
    ($f:expr, $all:expr, $($rust:ident = $vk:literal),* $(,)?) => {{
        let mut left = vec![];
        for n in $all {
            match n.to_bytes() { $($vk => $f.$rust = 1,)* _ => left.push(n) }
        }
        left
    }};
}
impl Guest for DlssLib {
    fn name(&self) -> &str {
        "DLSS"
    }
    fn instance(&mut self) -> Vec<CString> {
        unsafe { names(self.need.instance_count, self.need.instance) }.into_iter().map(Into::into).collect()
    }
    fn device(&mut self, _: vk::Instance, phys: vk::PhysicalDevice) -> Result<Vec<CString>> {
        check("run here", unsafe { (self.api.supported)(DLSS, &Adapter { phys, ..Default::default() }) })?;
        let n = &self.need;
        ensure!(n.compute_queues + n.graphics_queues == 0, "This version of Streamline wants queues of its own.");
        Ok(unsafe { names(n.device_count, n.device) }.into_iter().map(Into::into).collect())
    }
    fn features(&mut self, _: vk::Instance, _: vk::PhysicalDevice, chain: *mut c_void) -> Result<*mut c_void> {
        let mut left = vec![];
        let mut at = chain.cast::<vk::BaseOutStructure>();
        while let Some(s) = unsafe { at.as_mut() } {
            if s.s_type == vk::StructureType::PHYSICAL_DEVICE_VULKAN_1_2_FEATURES {
                let f = unsafe { &mut *at.cast::<vk::PhysicalDeviceVulkan12Features>() };
                left.extend(switch!(
                    f,
                    unsafe { names(self.need.v12_count, self.need.v12) },
                    buffer_device_address = b"bufferDeviceAddress",
                    timeline_semaphore = b"timelineSemaphore",
                    descriptor_indexing = b"descriptorIndexing",
                    shader_float16 = b"shaderFloat16",
                    shader_int8 = b"shaderInt8",
                    storage_buffer8_bit_access = b"storageBuffer8BitAccess",
                    scalar_block_layout = b"scalarBlockLayout",
                    host_query_reset = b"hostQueryReset",
                    runtime_descriptor_array = b"runtimeDescriptorArray",
                    descriptor_binding_partially_bound = b"descriptorBindingPartiallyBound",
                    shader_storage_buffer_array_non_uniform_indexing = b"shaderStorageBufferArrayNonUniformIndexing",
                    shader_sampled_image_array_non_uniform_indexing = b"shaderSampledImageArrayNonUniformIndexing",
                    vulkan_memory_model = b"vulkanMemoryModel",
                    sampler_filter_minmax = b"samplerFilterMinmax"
                ));
            }
            if s.s_type == vk::StructureType::PHYSICAL_DEVICE_VULKAN_1_3_FEATURES {
                let f = unsafe { &mut *at.cast::<vk::PhysicalDeviceVulkan13Features>() };
                left.extend(switch!(
                    f,
                    unsafe { names(self.need.v13_count, self.need.v13) },
                    synchronization2 = b"synchronization2",
                    dynamic_rendering = b"dynamicRendering",
                    maintenance4 = b"maintenance4",
                    subgroup_size_control = b"subgroupSizeControl",
                    compute_full_subgroups = b"computeFullSubgroups",
                    private_data = b"privateData"
                ));
            }
            at = s.p_next;
        }
        ensure!(left.is_empty(), "It asks for Vulkan features Skald does not know: {left:?}.");
        Ok(chain)
    }
    fn hook(&self) -> Option<vk::PFN_vkGetDeviceProcAddr> {
        // Nur wenn DLSS mitkommt: Es zählt an den Fensterfunktionen die Bilder mit
        self.refused.is_none().then(|| unsafe {
            std::mem::transmute::<*const c_void, vk::PFN_vkGetDeviceProcAddr>(self.api.device_proc as *const c_void)
        })
    }
    fn refuse(&mut self, why: String) {
        log::warn!("DLSS stays off: {why}");
        self.refused = Some(why);
    }
}

pub struct Dlss {
    gpu: Arc<Gpu>,
    lib: &'static DlssLib,
    set: SetOptions,
    /// Damit wurde zuletzt gerechnet: Ausgabegröße und Stufe
    now: ([u32; 2], u32),
}
impl Dlss {
    pub fn new(gpu: &Arc<Gpu>) -> Option<Self> {
        let lib = dll::kept()?.dlss.as_ref().ok().filter(|l| l.refused.is_none())?;
        let start = || -> Result<Self> {
            let (device, instance) = (gpu.dev.handle(), gpu.instance.handle());
            let family = [0, gpu.family];
            let i = VulkanInfo {
                device,
                instance,
                phys: gpu.phys,
                compute: family,
                graphics: family,
                ..Default::default()
            };
            check("use the graphics card", unsafe { (lib.api.vulkan)(&i) })?;
            let mut f = std::ptr::null_mut();
            check("be set up", unsafe { (lib.api.function)(DLSS, c"slDLSSSetOptions".as_ptr(), &mut f) })?;
            ensure!(!f.is_null(), "DLSS has no slDLSSSetOptions.");
            let set = unsafe { std::mem::transmute::<*mut c_void, SetOptions>(f) };
            Ok(Self { gpu: gpu.clone(), lib, set, now: ([0; 2], 0) })
        };
        start().inspect_err(|e| log::warn!("DLSS stays off: {e:#}")).ok()
    }
}
/// Stufe von Streamline zu einem Verhältnis: 6 = DLAA, 3 = Quality, 2 = Balanced, 1 = Performance, 4 = Ultra Performance
fn mode(scale: f32) -> u32 {
    [(0.99, 6), (0.62, 3), (0.54, 2), (0.42, 1)].iter().find(|m| scale > m.0).map_or(4, |m| m.1)
}
impl Upscaler for Dlss {
    fn ready(&mut self, _: &Targets) -> Result<bool> {
        Ok(true)
    }
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> Result<()> {
        let (api, t, out) = (&self.lib.api, x.t, &x.t.full.taa[x.cur]);
        let port = Viewport::default();
        let mode = mode(t.res[0] as f32 / t.out[0] as f32);
        let new = self.now != (t.out, mode);
        if new {
            let o = Options { mode, w: t.out[0], h: t.out[1], ..Default::default() };
            check("change its mode", unsafe { (self.set)(&port, &o) })?;
            self.now = (t.out, mode);
        }
        let mut token = std::ptr::null_mut();
        check("count frames", unsafe { (api.token)(&mut token, std::ptr::null()) })?;
        check("take the camera", unsafe { (api.constants)(&constants(x, fresh || new), token, &port) })?;

        let (color, depth) = (&t.hdr[x.cur], &t.depth[x.cur]);
        cmd.sampled(&[color, &t.motion, &t.mask]).storage(&[out]).using(depth, Use::Sampled);
        let pics = [depth, &t.motion, color, out, &t.mask];
        let res: Vec<_> = pics.iter().zip(TAGS).map(|(i, k)| Resource::of(i, layout(k))).collect();
        let tag =
            |(r, k): (&Resource, u32)| Tag { resource: r, kind: k, extent: [0, 0, r.w, r.h], ..Default::default() };
        let tags: Vec<_> = res.iter().zip(TAGS).map(tag).collect();
        check("take the pictures", unsafe { (api.tags)(token, &port, tags.as_ptr(), tags.len() as u32, cmd.raw()) })?;
        let r = unsafe { (api.evaluate)(DLSS, token, &(&raw const port).cast(), 1, cmd.raw()) };
        cmd.rebind();
        check("draw this frame", r)
    }
}
fn layout(tag: u32) -> Use {
    if tag == TAGS[3] { Use::Storage } else { Use::Sampled }
}
/// Die Kamera, zeilenweise für Zeilenvektoren. Das sind dieselben Zahlen wie unsere spaltenweisen
fn constants(x: &Ctx, reset: bool) -> Constants {
    let (e, inv) = (x.eye, x.eye.view.inverse());
    let proj = e.vp_clean * inv;
    let to_prev = x.last.vp * e.vp_clean.inverse();
    Constants {
        view_to_clip: proj.to_cols_array(),
        clip_to_view: proj.inverse().to_cols_array(),
        clip_to_prev: to_prev.to_cols_array(),
        prev_to_clip: to_prev.inverse().to_cols_array(),
        jitter: e.jitter.into(),
        pos: e.pos.into(),
        right: inv.x_axis.truncate().into(),
        up: inv.y_axis.truncate().into(),
        ahead: (-inv.z_axis.truncate()).into(),
        near: super::super::eye::NEAR,
        far: 1e5,
        fov: x.v.cam.fov.to_radians(),
        aspect: x.t.out[0] as f32 / x.t.out[1] as f32,
        reset: reset as u8,
        ..Default::default()
    }
}
impl Drop for Dlss {
    fn drop(&mut self) {
        self.gpu.wait_idle();
        unsafe { (self.lib.api.free)(DLSS, &Viewport::default()) };
    }
}
