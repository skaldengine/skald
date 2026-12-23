//! Die Grafikkarte: Gerät, Warteschlange und alles, was es davon nur einmal gibt.
mod bindless;
mod buffer;
mod card;
mod extras;
mod features;
mod frames;
mod garbage;
mod image;
mod instance;
mod loader;
mod memory;
mod side;
mod survey;
mod upload;
mod usage;

pub use buffer::{Buffer, gpu_location_readback};
pub use card::Limits;
pub use extras::{EXTRAS, Extra, ExtraInfo, Extras, Usual, extra, survey_extras};
pub use frames::{FRAMES, FrameData};
pub(crate) use garbage::Garbage;
pub use image::{Image, ImageDesc};
pub use instance::{Messages, has_validation};
pub use loader::Loader;
pub(crate) use side::Side;
pub use survey::{CardInfo, cards};
pub use usage::Use;
pub(crate) use usage::shaders;

use anyhow::Result;
use ash::{ext, khr, vk};
use bindless::{Bindless, Slots};
use card::Card;
use gpu_allocator::{
    AllocationSizes,
    vulkan::{Allocator, AllocatorCreateDesc},
};
use parking_lot::Mutex;
use std::{
    ffi::CString,
    sync::{Arc, atomic::AtomicU64},
};

pub struct Gpu {
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub phys: vk::PhysicalDevice,
    pub dev: ash::Device,
    pub queue: vk::Queue,
    /// Beim Laden schickt ein zweiter Thread Befehle ab. Die Warteschlange verträgt nur einen gleichzeitig.
    pub(crate) queue_lock: Mutex<()>,
    pub family: u32,
    /// Zweite Warteschlange, die neben der ersten rechnet, siehe `cmd/aside.rs`
    pub(crate) side: Option<Side>,
    pub mesh: ext::mesh_shader::Device,
    pub accel: khr::acceleration_structure::Device,
    /// Nur mit [`Extra::RayPipeline`]
    pub rays: Option<khr::ray_tracing_pipeline::Device>,
    /// Was die Karte über die Pflicht hinaus kann
    pub extras: Extras,
    pub limits: Limits,
    pub messages: Arc<Messages>,
    pub set_layout: vk::DescriptorSetLayout,
    pub layout: vk::PipelineLayout,
    pub(crate) set: vk::DescriptorSet,
    pub(crate) alloc: Mutex<Allocator>,
    sampled: Mutex<Slots>,
    storage: Mutex<Slots>,
    pub(crate) timeline: vk::Semaphore,
    pub(crate) submitted: AtomicU64,
    pub(crate) frames: Vec<Mutex<FrameData>>,
    pub(crate) frame: AtomicU64,
    pub(crate) garbage: Mutex<Vec<Garbage>>,
    pub(crate) ring_pos: AtomicU64,
    /// Zeiten des zuletzt fertigen Frames in Millisekunden.
    pub timings: Mutex<Vec<(String, f32)>>,
    /// Vom ersten bis zum letzten Abschnitt dieses Bildes in µs. Läuft etwas nebenher, ist es weniger als die Summe
    pub(crate) span: AtomicU64,
    /// So lange hat das letzte Bild auf Karte, Treiber und Bildschirm gewartet (µs)
    pub waited: AtomicU64,
    imm_pool: Mutex<vk::CommandPool>,
}

impl Gpu {
    /// `validation`: Vulkan-Prüfschicht einschalten (langsamer, findet Fehler).
    pub fn new(display: Option<raw_window_handle::RawDisplayHandle>, validation: bool) -> Result<Arc<Self>> {
        let (entry, instance, messages) = instance::open(display, validation)?;
        let card = Card::best(&instance)?;
        let extras = Extras::find(&instance, &card);
        let dev = features::device(&instance, &card, &extras, display.is_some())?;
        let queue = unsafe { dev.get_device_queue(card.family, 0) };
        let side = match card.side.filter(|_| extras.has(Extra::AsyncCompute)) {
            Some(s) => Some(Side::new(&dev, s.family, s.queues)?),
            None => None,
        };
        let limits = card.limits(&instance)?;
        let alloc = Allocator::new(&AllocatorCreateDesc {
            instance: instance.clone(),
            device: dev.clone(),
            physical_device: card.phys,
            debug_settings: Default::default(),
            buffer_device_address: true,
            // Kleinere Blöcke: Weniger liegt brach, und einer lässt sich ohne Ruck anlegen und freigeben
            allocation_sizes: AllocationSizes::new(64 << 20, 64 << 20),
        })?;
        let all = Bindless::new(&dev)?;
        all.samplers(&dev)?;
        let mut gpu = Self {
            timeline: timeline(&dev)?,
            imm_pool: Mutex::new(immediate_pool(&dev, card.family)?),
            mesh: ext::mesh_shader::Device::new(&instance, &dev),
            accel: khr::acceleration_structure::Device::new(&instance, &dev),
            rays: extras.has(Extra::RayPipeline).then(|| khr::ray_tracing_pipeline::Device::new(&instance, &dev)),
            extras,
            entry,
            instance,
            phys: card.phys,
            queue,
            queue_lock: Mutex::new(()),
            family: card.family,
            side,
            limits,
            messages,
            set_layout: all.set_layout,
            layout: all.layout,
            set: all.set,
            alloc: Mutex::new(alloc),
            // Platz 0 ist fest vergeben, siehe `fixed_image`
            sampled: Mutex::new(Slots::from(1)),
            storage: Mutex::new(Slots::from(0)),
            submitted: AtomicU64::new(0),
            frames: vec![],
            frame: AtomicU64::new(0),
            garbage: Mutex::new(vec![]),
            ring_pos: AtomicU64::new(0),
            timings: Mutex::new(vec![]),
            span: AtomicU64::new(0),
            waited: AtomicU64::new(0),
            dev,
        };
        for _ in 0..FRAMES {
            let f = FrameData::new(&gpu)?;
            gpu.frames.push(Mutex::new(f));
        }
        Ok(Arc::new(gpu))
    }
    /// Alle Familien, deren Warteschlangen Skald benutzt
    fn families(&self) -> Vec<u32> {
        std::iter::once(self.family).chain(self.side.as_ref().map(|s| s.family)).collect()
    }
    pub fn wait_idle(&self) {
        unsafe {
            let _q = self.queue_lock.lock();
            let _ = self.dev.device_wait_idle();
        }
    }
    pub fn name(&self, _n: &str) -> CString {
        CString::new(_n).unwrap_or_default()
    }
}
/// Erst fertig rechnen lassen, dann Speicher freigeben.
impl Drop for Gpu {
    fn drop(&mut self) {
        self.wait_idle();
    }
}

/// Zähler der fertigen Bilder
fn timeline(dev: &ash::Device) -> Result<vk::Semaphore> {
    let mut tl = vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE).initial_value(0);
    Ok(unsafe { dev.create_semaphore(&vk::SemaphoreCreateInfo::default().push_next(&mut tl), None)? })
}

/// Für die Einmal-Befehle beim Laden
fn immediate_pool(dev: &ash::Device, family: u32) -> Result<vk::CommandPool> {
    let ci =
        vk::CommandPoolCreateInfo::default().queue_family_index(family).flags(vk::CommandPoolCreateFlags::TRANSIENT);
    Ok(unsafe { dev.create_command_pool(&ci, None)? })
}
