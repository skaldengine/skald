//! Die Grafikkarte: Gerät, Warteschlange und alles, was es davon nur einmal gibt.
mod able;
mod bindless;
mod buffer;
mod card;
mod demands;
mod extras;
mod features;
mod formats;
mod frames;
mod garbage;
mod guest;
mod image;
mod instance;
mod loader;
mod memory;
mod rest;
mod role;
mod side;
mod survey;
mod trail;
mod turns;
mod upload;
mod usage;
mod words;

pub use buffer::{Buffer, gpu_location_readback, gpu_location_transit};
pub use card::Limits;
pub(crate) use demands::is_off;
pub use demands::{Lacks, Parts};
pub use extras::{EXTRAS, Extra, ExtraInfo, Extras, Usual, extra, survey_extras};
pub use frames::{FRAMES, FrameData, SPARE};
pub(crate) use garbage::{Bin, Garbage};
pub use guest::{Guest, Guests};
pub use image::{Image, ImageDesc};
pub use instance::{Messages, has_validation};
pub use loader::Loader;
pub(crate) use rest::Rest;
pub use rest::{Hold, nap};
pub(crate) use side::Side;
pub use survey::{CardInfo, cards};
pub use usage::Use;
pub(crate) use usage::{building, shaders};
pub use words::missing_words;

use anyhow::{Context, Result};
use ash::{ext, khr, vk};
use bindless::{Bindless, Room, Slots};
use card::Card;
use gpu_allocator::{
    AllocationSizes,
    vulkan::{Allocator, AllocatorCreateDesc},
};
use parking_lot::Mutex;
use role::Role;
use std::{
    ffi::CString,
    sync::{Arc, atomic::AtomicU64},
    time::Instant,
};

pub struct Gpu {
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub phys: vk::PhysicalDevice,
    pub dev: ash::Device,
    pub queue: vk::Queue,
    /// Beim Laden schickt ein zweiter Thread Befehle ab. Die Warteschlange verträgt nur einen gleichzeitig.
    pub(crate) queue_lock: Mutex<()>,
    /// Dasselbe für die Warteschlange zum Anzeigen, falls sie eine eigene ist
    pub(crate) side_lock: Mutex<()>,
    pub family: u32,
    /// Zweite Warteschlange, die neben der ersten rechnet, siehe `cmd/aside.rs`
    pub(crate) side: Option<Side>,
    /// Mit den Fensterfunktionen eines Gastes, falls er sie sehen will
    pub(crate) hooked: ash::Instance,
    pub(crate) mesh: Option<ext::mesh_shader::Device>,
    pub(crate) accel: Option<khr::acceleration_structure::Device>,
    /// Nur mit [`Extra::RayPipeline`]
    pub rays: Option<khr::ray_tracing_pipeline::Device>,
    /// Was die Karte über die Pflicht hinaus kann
    pub extras: Extras,
    pub limits: Limits,
    pub(crate) role: Option<Role>,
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
    pub(crate) garbage: Bin,
    /// Zeiten des zuletzt fertigen Frames in Millisekunden.
    pub timings: Mutex<Vec<(String, f32)>>,
    /// Vom ersten bis zum letzten Abschnitt dieses Bildes in µs. Läuft etwas nebenher, ist es weniger als die Summe
    pub(crate) span: AtomicU64,
    /// So lange hat das letzte Bild auf Karte, Treiber und Bildschirm gewartet (µs)
    pub waited: AtomicU64,
    pub(crate) rest: Rest,
    imm_pool: Mutex<vk::CommandPool>,
    /// Arten von Bildern, nach denen die Karte schon gefragt wurde, siehe `able.rs`
    known: Mutex<able::Known>,
    /// Siehe [`Self::memory`]
    asked: Mutex<Option<(Instant, (u64, u64))>>,
    refused: Mutex<memory::Refused>,
    pub(crate) trail: Option<trail::Trail>,
    /// Siehe [`Self::world`]
    pub(crate) world: Mutex<Option<Arc<crate::Accel>>>,
    /// Siehe [`Self::meshes_built`]
    pub(crate) meshes_built: AtomicU64,
    /// Nummer des Bildes nach dem, das sie zuletzt gebaut hat, siehe [`Gpu::world_stands`]
    pub(crate) world_at: AtomicU64,
}

impl Gpu {
    /// `validation`: Vulkan-Prüfschicht einschalten (langsamer, findet Fehler).
    pub fn new(
        display: Option<raw_window_handle::RawDisplayHandle>,
        validation: bool,
        guests: &mut Guests,
    ) -> Result<Arc<Self>> {
        Self::on(instance::load()?, display, validation, guests)
    }
    pub fn on(
        entry: ash::Entry,
        display: Option<raw_window_handle::RawDisplayHandle>,
        validation: bool,
        guests: &mut Guests,
    ) -> Result<Arc<Self>> {
        let more: Vec<_> = guests.iter_mut().flat_map(|g| g.instance()).collect();
        let (entry, instance, messages) = instance::open(entry, display, validation, &more)?;
        let card = Card::best(&instance)?;
        let extras = Extras::find(&instance, &card);
        let dev = features::device(&instance, &card, &extras, display.is_some(), guests)?;
        let hooked = guest::hooked(&instance, guests.iter().find_map(|g| g.hook()));
        let queue = unsafe { dev.get_device_queue(card.family, 0) };
        let side = match card.side.filter(|_| extras.side()) {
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
            allocation_sizes: AllocationSizes::new(64 << 20, 16 << 20),
        })?;
        let whole = extras.has(Extra::Mesh) && extras.has(Extra::Rays);
        let room = if whole { Room::FULL } else { Room::within(limits.places) };
        let [sampled, storage] = room.slots(&limits.name);
        let all = Bindless::new(&dev, room, extras.has(Extra::Rays))?;
        all.samplers(&dev, extras.parts().solid)?;
        let mut gpu = Self {
            timeline: timeline(&dev)?,
            world: Mutex::new(None),
            meshes_built: AtomicU64::new(0),
            world_at: AtomicU64::new(0),
            imm_pool: Mutex::new(immediate_pool(&dev, card.family)?),
            mesh: extras.has(Extra::Mesh).then(|| ext::mesh_shader::Device::new(&instance, &dev)),
            accel: extras.has(Extra::Rays).then(|| khr::acceleration_structure::Device::new(&instance, &dev)),
            rays: extras.has(Extra::RayPipeline).then(|| khr::ray_tracing_pipeline::Device::new(&instance, &dev)),
            extras,
            entry,
            instance,
            phys: card.phys,
            queue,
            hooked,
            queue_lock: Mutex::new(()),
            side_lock: Mutex::new(()),
            family: card.family,
            side,
            limits,
            role: card.role,
            messages,
            set_layout: all.set_layout,
            layout: all.layout,
            set: all.set,
            alloc: Mutex::new(alloc),
            // Platz 0 ist fest vergeben, siehe `fixed_image`
            sampled: Mutex::new(sampled),
            storage: Mutex::new(storage),
            submitted: AtomicU64::new(0),
            frames: vec![],
            frame: AtomicU64::new(0),
            garbage: Bin::default(),
            timings: Mutex::new(vec![]),
            span: AtomicU64::new(0),
            waited: AtomicU64::new(0),
            rest: Rest::new(),
            known: Default::default(),
            asked: Mutex::new(None),
            refused: Default::default(),
            trail: None,
            dev,
        };
        for _ in 0..FRAMES {
            let f = FrameData::new(&gpu)?;
            gpu.frames.push(Mutex::new(f));
        }
        if validation && std::env::var_os("SKALD_STEPS").is_some() {
            gpu.lay_trail()?;
        }
        Ok(Arc::new(gpu))
    }
    /// Alle Familien, deren Warteschlangen Skald benutzt
    fn families(&self) -> Vec<u32> {
        std::iter::once(self.family).chain(self.side.as_ref().map(|s| s.family)).collect()
    }
    /// Gibt es eine Warteschlange, die anzeigen kann, während die erste zeichnet? Ohne sie keine Zwischenbilder
    pub fn shows_beside(&self) -> bool {
        self.side.is_some()
    }
    pub(crate) fn rt(&self) -> Result<&khr::acceleration_structure::Device> {
        self.accel.as_ref().with_context(|| format!("{} was started without ray tracing.", self.limits.name))
    }
    pub fn wait_idle(&self) {
        unsafe {
            let (_q, _s) = (self.queue_lock.lock(), self.side_lock.lock());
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
