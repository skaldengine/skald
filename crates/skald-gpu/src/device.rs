use anyhow::{Context, Result, bail};
use ash::{ext, khr, vk};
use gpu_allocator::{
    MemoryLocation,
    vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator, AllocatorCreateDesc},
};
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64, Ordering},
    },
};

pub const FRAMES: usize = 2;
const MAX_SAMPLED: u32 = 16384;
const MAX_STORAGE: u32 = 4096;
const RING: u64 = 32 << 20;
const MAX_QUERIES: u32 = 256;

pub struct Buffer {
    pub raw: vk::Buffer,
    pub addr: u64,
    pub size: u64,
    pub(crate) alloc: Option<Allocation>,
}
impl Buffer {
    /// Beschreibbarer Speicher (nur bei CPU-sichtbaren Buffern).
    pub fn mapped(&mut self) -> &mut [u8] {
        self.alloc.as_mut().unwrap().mapped_slice_mut().expect("the buffer is not visible to the CPU")
    }
    pub fn read(&self) -> &[u8] {
        self.alloc.as_ref().unwrap().mapped_slice().expect("the buffer is not visible to the CPU")
    }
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
        let shaders = S::COMPUTE_SHADER | S::FRAGMENT_SHADER | S::PRE_RASTERIZATION_SHADERS;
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
            Use::Storage => (L::GENERAL, shaders, A::SHADER_STORAGE_READ | A::SHADER_STORAGE_WRITE),
            Use::CopySrc => (L::TRANSFER_SRC_OPTIMAL, S::ALL_TRANSFER, A::TRANSFER_READ),
            Use::CopyDst => (L::TRANSFER_DST_OPTIMAL, S::ALL_TRANSFER, A::TRANSFER_WRITE),
            Use::Present => (L::PRESENT_SRC_KHR, S::ALL_COMMANDS, A::NONE),
        }
    }
    pub(crate) fn writes(self) -> bool {
        matches!(self, Use::Color | Use::Depth | Use::Storage | Use::CopyDst | Use::Undefined)
    }
}

pub struct ImageDesc<'a> {
    pub name: &'a str,
    pub format: vk::Format,
    pub size: [u32; 3],
    pub mips: u32,
    pub layers: u32,
    pub usage: vk::ImageUsageFlags,
}
impl<'a> ImageDesc<'a> {
    pub fn d2(name: &'a str, format: vk::Format, w: u32, h: u32) -> Self {
        Self {
            name,
            format,
            size: [w, h, 1],
            mips: 1,
            layers: 1,
            usage: vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC,
        }
    }
    pub fn d3(name: &'a str, format: vk::Format, w: u32, h: u32, d: u32) -> Self {
        Self { size: [w, h, d], ..Self::d2(name, format, w, h) }
    }
    pub fn mips(mut self, m: u32) -> Self {
        self.mips = m;
        self
    }
    pub fn storage(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::STORAGE;
        self
    }
    pub fn color(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::COLOR_ATTACHMENT;
        self
    }
    pub fn depth(mut self) -> Self {
        self.usage |= vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
        self.usage &= !vk::ImageUsageFlags::TRANSFER_DST;
        self
    }
}

pub struct Image {
    pub raw: vk::Image,
    pub view: vk::ImageView,
    pub mip_views: Vec<vk::ImageView>,
    pub format: vk::Format,
    pub size: [u32; 3],
    pub mips: u32,
    pub aspect: vk::ImageAspectFlags,
    /// Index in das bindless Textur-Array.
    pub tex: u32,
    /// Indizes in das bindless Storage-Array, einer pro Mip.
    pub rw: Vec<u32>,
    pub(crate) state: AtomicU32,
    pub(crate) alloc: Option<Allocation>,
}
impl Image {
    pub fn w(&self) -> u32 {
        self.size[0]
    }
    pub fn h(&self) -> u32 {
        self.size[1]
    }
}

struct Slots {
    free: Vec<u32>,
    next: u32,
}
impl Slots {
    fn get(&mut self) -> u32 {
        self.free.pop().unwrap_or_else(|| {
            self.next += 1;
            self.next - 1
        })
    }
}

pub(crate) enum Garbage {
    Buffer(vk::Buffer, Allocation),
    Image(vk::Image, Vec<vk::ImageView>, Allocation, u32, Vec<u32>),
    Pipeline(vk::Pipeline),
    Accel(vk::AccelerationStructureKHR),
}

pub struct FrameData {
    pub(crate) pool: vk::CommandPool,
    pub(crate) cmd: vk::CommandBuffer,
    pub(crate) acquire: vk::Semaphore,
    pub(crate) queries: vk::QueryPool,
    pub(crate) ring: Buffer,
    pub(crate) value: u64,
    pub(crate) scopes: Vec<(String, u32, u32)>,
    garbage: Vec<Garbage>,
}

#[derive(Clone, Debug, Default)]
pub struct Limits {
    pub name: String,
    pub vendor: u32,
    pub driver: String,
    pub vram: u64,
    pub scratch_align: u64,
    pub timestamp_ns: f64,
}

/// Aufrufbar aus dem Dev-Modus: gesammelte Meldungen der Vulkan-Prüfschicht.
#[derive(Default)]
pub struct Messages(pub Mutex<Vec<String>>);

pub struct Gpu {
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub phys: vk::PhysicalDevice,
    pub dev: ash::Device,
    pub queue: vk::Queue,
    /// Beim Laden schickt ein zweiter Thread Befehle ab. Die Warteschlange verträgt nur einen gleichzeitig.
    pub(crate) queue_lock: Mutex<()>,
    pub family: u32,
    pub mesh: ext::mesh_shader::Device,
    pub accel: khr::acceleration_structure::Device,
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
    imm_pool: Mutex<vk::CommandPool>,
    mem_budget: bool,
}

unsafe extern "system" fn debug_cb(
    sev: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    user: *mut c_void,
) -> vk::Bool32 {
    unsafe {
        let msg = CStr::from_ptr((*data).p_message).to_string_lossy().to_string();
        let out = &*(user as *const Messages);
        let mut v = out.0.lock();
        if v.len() < 200 && !v.contains(&msg) {
            eprintln!("[vulkan {sev:?}] {msg}");
            v.push(msg);
        }
    }
    vk::FALSE
}

impl Gpu {
    /// `validation`: Vulkan-Prüfschicht einschalten (langsamer, findet Fehler).
    pub fn new(display: Option<raw_window_handle::RawDisplayHandle>, validation: bool) -> Result<Arc<Self>> {
        unsafe {
            let entry = ash::Entry::load().context("Vulkan is not installed. Update the graphics driver")?;
            let app = vk::ApplicationInfo::default()
                .api_version(vk::API_VERSION_1_3)
                .engine_name(c"Skald")
                .application_name(c"Skald");
            let mut exts: Vec<*const c_char> = match display {
                Some(d) => ash_window::enumerate_required_extensions(d)?.to_vec(),
                None => vec![],
            };
            let layer = c"VK_LAYER_KHRONOS_validation";
            let have_layer = validation
                && entry.enumerate_instance_layer_properties()?.iter().any(|l| l.layer_name_as_c_str() == Ok(layer));
            if validation && !have_layer {
                log::warn!(
                    "Vulkan validation layer not found. Install the Vulkan SDK or put its Bin folder at tools/vksdk/Bin"
                );
            }
            let layers = if have_layer { vec![layer.as_ptr()] } else { vec![] };
            if have_layer {
                exts.push(ext::debug_utils::NAME.as_ptr());
            }
            let messages = Arc::new(Messages::default());
            let instance = entry.create_instance(
                &vk::InstanceCreateInfo::default()
                    .application_info(&app)
                    .enabled_extension_names(&exts)
                    .enabled_layer_names(&layers),
                None,
            )?;
            if have_layer {
                let du = ext::debug_utils::Instance::new(&entry, &instance);
                du.create_debug_utils_messenger(
                    &vk::DebugUtilsMessengerCreateInfoEXT::default()
                        .message_severity(
                            vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                                | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
                        )
                        .message_type(vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION)
                        .pfn_user_callback(Some(debug_cb))
                        .user_data(Arc::as_ptr(&messages) as *mut c_void),
                    None,
                )?;
            }

            // Beste Karte mit allen Pflicht-Erweiterungen wählen.
            let need = [
                ext::mesh_shader::NAME,
                khr::ray_query::NAME,
                khr::acceleration_structure::NAME,
                khr::deferred_host_operations::NAME,
            ];
            let mut best: Option<((bool, u64), vk::PhysicalDevice, String, vk::PhysicalDeviceProperties, bool)> = None;
            let mut missing = vec![];
            for p in instance.enumerate_physical_devices()? {
                let props = instance.get_physical_device_properties(p);
                let have = instance.enumerate_device_extension_properties(p)?;
                let lacks: Vec<_> =
                    need.iter().filter(|n| !have.iter().any(|h| h.extension_name_as_c_str() == Ok(**n))).collect();
                let name = props.device_name_as_c_str()?.to_string_lossy().to_string();
                if !lacks.is_empty() || props.api_version < vk::API_VERSION_1_3 {
                    missing.push(format!("{name}: lacks {lacks:?}"));
                    continue;
                }
                let mem = instance.get_physical_device_memory_properties(p);
                let vram: u64 = mem
                    .memory_heaps_as_slice()
                    .iter()
                    .filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
                    .map(|h| h.size)
                    .max()
                    .unwrap_or(0);
                let score = (props.device_type == vk::PhysicalDeviceType::DISCRETE_GPU, vram);
                if best.as_ref().is_none_or(|(s, ..)| *s < score) {
                    let budget = have.iter().any(|h| h.extension_name_as_c_str() == Ok(ext::memory_budget::NAME));
                    best = Some((score, p, name, props, budget));
                }
            }
            let Some(((_, vram), phys, name, props, mem_budget)) = best else {
                bail!(
                    "No suitable graphics card found. Skald needs Vulkan 1.3 with mesh shaders and ray queries (RTX 20, RX 6000, Arc A or newer). {missing:?}"
                )
            };
            let family = instance
                .get_physical_device_queue_family_properties(phys)
                .iter()
                .position(|q| q.queue_flags.contains(vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE))
                .context("no graphics queue")? as u32;

            let mut dexts: Vec<*const c_char> = need.iter().map(|n| n.as_ptr()).collect();
            if display.is_some() {
                dexts.push(khr::swapchain::NAME.as_ptr());
            }
            if mem_budget {
                dexts.push(ext::memory_budget::NAME.as_ptr());
            }
            let core = vk::PhysicalDeviceFeatures::default()
                .shader_storage_image_read_without_format(true)
                .shader_storage_image_write_without_format(true)
                .sampler_anisotropy(true)
                .independent_blend(true)
                .shader_int64(true)
                .shader_int16(true)
                .multi_draw_indirect(true)
                // Die Nummer des Dreiecks im Fragment-Shader verlangt es
                .geometry_shader(true)
                .texture_compression_bc(true);
            let mut v11 = vk::PhysicalDeviceVulkan11Features::default()
                .storage_buffer16_bit_access(true)
                .shader_draw_parameters(true);
            let mut v12 = vk::PhysicalDeviceVulkan12Features::default()
                .buffer_device_address(true)
                .descriptor_indexing(true)
                .runtime_descriptor_array(true)
                .descriptor_binding_partially_bound(true)
                .descriptor_binding_sampled_image_update_after_bind(true)
                .descriptor_binding_storage_image_update_after_bind(true)
                .descriptor_binding_update_unused_while_pending(true)
                .shader_sampled_image_array_non_uniform_indexing(true)
                .shader_storage_image_array_non_uniform_indexing(true)
                .scalar_block_layout(true)
                .timeline_semaphore(true)
                .host_query_reset(true)
                .draw_indirect_count(true)
                .storage_buffer8_bit_access(true)
                .shader_int8(true)
                .shader_float16(true)
                .vulkan_memory_model(true)
                .vulkan_memory_model_device_scope(true)
                .sampler_filter_minmax(true);
            let mut v13 = vk::PhysicalDeviceVulkan13Features::default()
                .dynamic_rendering(true)
                .synchronization2(true)
                .maintenance4(true)
                .shader_demote_to_helper_invocation(true);
            let mut ms = vk::PhysicalDeviceMeshShaderFeaturesEXT::default().mesh_shader(true).task_shader(true);
            let mut asf = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default()
                .acceleration_structure(true)
                .descriptor_binding_acceleration_structure_update_after_bind(true);
            let mut rq = vk::PhysicalDeviceRayQueryFeaturesKHR::default().ray_query(true);
            let prio = [1.0];
            let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&prio)];
            let dev = instance
                .create_device(
                    phys,
                    &vk::DeviceCreateInfo::default()
                        .queue_create_infos(&queues)
                        .enabled_extension_names(&dexts)
                        .enabled_features(&core)
                        .push_next(&mut v11)
                        .push_next(&mut v12)
                        .push_next(&mut v13)
                        .push_next(&mut ms)
                        .push_next(&mut asf)
                        .push_next(&mut rq),
                    None,
                )
                .context("could not create the Vulkan device")?;
            let queue = dev.get_device_queue(family, 0);

            let mut asp = vk::PhysicalDeviceAccelerationStructurePropertiesKHR::default();
            let mut drv = vk::PhysicalDeviceDriverProperties::default();
            let mut p2 = vk::PhysicalDeviceProperties2::default().push_next(&mut asp).push_next(&mut drv);
            instance.get_physical_device_properties2(phys, &mut p2);
            let limits = Limits {
                name,
                vendor: props.vendor_id,
                driver: drv.driver_info_as_c_str()?.to_string_lossy().to_string(),
                vram,
                scratch_align: asp.min_acceleration_structure_scratch_offset_alignment as u64,
                timestamp_ns: props.limits.timestamp_period as f64,
            };

            let alloc = Allocator::new(&AllocatorCreateDesc {
                instance: instance.clone(),
                device: dev.clone(),
                physical_device: phys,
                debug_settings: Default::default(),
                buffer_device_address: true,
                allocation_sizes: Default::default(),
            })?;

            // Ein Descriptor-Set für alles.
            let all = vk::ShaderStageFlags::ALL;
            let bindings = [
                (vk::DescriptorType::SAMPLED_IMAGE, MAX_SAMPLED),
                (vk::DescriptorType::STORAGE_IMAGE, MAX_STORAGE),
                (vk::DescriptorType::SAMPLER, 16),
                (vk::DescriptorType::ACCELERATION_STRUCTURE_KHR, 4),
            ];
            let lb: Vec<_> = bindings
                .iter()
                .enumerate()
                .map(|(i, (t, n))| {
                    vk::DescriptorSetLayoutBinding::default()
                        .binding(i as u32)
                        .descriptor_type(*t)
                        .descriptor_count(*n)
                        .stage_flags(all)
                })
                .collect();
            let uab = vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND
                | vk::DescriptorBindingFlags::UPDATE_UNUSED_WHILE_PENDING;
            let fl = [uab, uab, vk::DescriptorBindingFlags::PARTIALLY_BOUND, uab];
            let mut bf = vk::DescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(&fl);
            let set_layout = dev.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default()
                    .flags(vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL)
                    .bindings(&lb)
                    .push_next(&mut bf),
                None,
            )?;
            let sizes: Vec<_> =
                bindings.iter().map(|(t, n)| vk::DescriptorPoolSize { ty: *t, descriptor_count: *n }).collect();
            let pool = dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND)
                    .max_sets(1)
                    .pool_sizes(&sizes),
                None,
            )?;
            let set = dev.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&[set_layout]),
            )?[0];
            let pc = [vk::PushConstantRange { stage_flags: all, offset: 0, size: 128 }];
            let layout = dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[set_layout]).push_constant_ranges(&pc),
                None,
            )?;

            // Feste Sampler. Reihenfolge muss zu shaders/skald.slang passen.
            let lin = vk::Filter::LINEAR;
            let near = vk::Filter::NEAREST;
            let (rep, clamp) = (vk::SamplerAddressMode::REPEAT, vk::SamplerAddressMode::CLAMP_TO_EDGE);
            for (i, (f, a, aniso, minmax)) in [
                (lin, rep, 8.0, None),
                (lin, clamp, 0.0, None),
                (near, clamp, 0.0, None),
                (lin, clamp, 0.0, Some(vk::SamplerReductionMode::MIN)),
                (lin, rep, 0.0, None),
            ]
            .into_iter()
            .enumerate()
            {
                let mut red = vk::SamplerReductionModeCreateInfo::default()
                    .reduction_mode(minmax.unwrap_or(vk::SamplerReductionMode::WEIGHTED_AVERAGE));
                let mut ci = vk::SamplerCreateInfo::default()
                    .mag_filter(f)
                    .min_filter(f)
                    .mipmap_mode(if f == lin && minmax.is_none() {
                        vk::SamplerMipmapMode::LINEAR
                    } else {
                        vk::SamplerMipmapMode::NEAREST
                    })
                    .address_mode_u(a)
                    .address_mode_v(a)
                    .address_mode_w(a)
                    .anisotropy_enable(aniso > 1.0)
                    .max_anisotropy(aniso)
                    .max_lod(vk::LOD_CLAMP_NONE);
                if minmax.is_some() {
                    ci = ci.push_next(&mut red);
                }
                let s = dev.create_sampler(&ci, None)?;
                dev.update_descriptor_sets(
                    &[vk::WriteDescriptorSet::default()
                        .dst_set(set)
                        .dst_binding(2)
                        .dst_array_element(i as u32)
                        .descriptor_type(vk::DescriptorType::SAMPLER)
                        .image_info(&[vk::DescriptorImageInfo { sampler: s, ..Default::default() }])],
                    &[],
                );
            }

            let mut tl =
                vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE).initial_value(0);
            let timeline = dev.create_semaphore(&vk::SemaphoreCreateInfo::default().push_next(&mut tl), None)?;
            let imm_pool = dev.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(family)
                    .flags(vk::CommandPoolCreateFlags::TRANSIENT),
                None,
            )?;

            let mut gpu = Self {
                mesh: ext::mesh_shader::Device::new(&instance, &dev),
                accel: khr::acceleration_structure::Device::new(&instance, &dev),
                entry,
                instance,
                phys,
                queue,
                queue_lock: Mutex::new(()),
                family,
                limits,
                messages,
                set_layout,
                layout,
                set,
                alloc: Mutex::new(alloc),
                // Platz 0 ist fest vergeben, siehe `fixed_image`
                sampled: Mutex::new(Slots { free: vec![], next: 1 }),
                storage: Mutex::new(Slots { free: vec![], next: 0 }),
                timeline,
                submitted: AtomicU64::new(0),
                frames: vec![],
                frame: AtomicU64::new(0),
                garbage: Mutex::new(vec![]),
                ring_pos: AtomicU64::new(0),
                timings: Mutex::new(vec![]),
                imm_pool: Mutex::new(imm_pool),
                mem_budget,
                dev,
            };
            for _ in 0..FRAMES {
                let pool = gpu.dev.create_command_pool(
                    &vk::CommandPoolCreateInfo::default()
                        .queue_family_index(family)
                        .flags(vk::CommandPoolCreateFlags::TRANSIENT),
                    None,
                )?;
                let cmd = gpu.dev.allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1),
                )?[0];
                let queries = gpu.dev.create_query_pool(
                    &vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(MAX_QUERIES),
                    None,
                )?;
                gpu.dev.reset_query_pool(queries, 0, MAX_QUERIES);
                let ring = gpu.buffer("frame ring", RING, MemoryLocation::CpuToGpu)?;
                let acquire = gpu.dev.create_semaphore(&Default::default(), None)?;
                gpu.frames.push(Mutex::new(FrameData {
                    pool,
                    cmd,
                    acquire,
                    queries,
                    ring,
                    value: 0,
                    scopes: vec![],
                    garbage: vec![],
                }));
            }
            Ok(Arc::new(gpu))
        }
    }

    pub fn buffer(&self, name: &str, size: u64, location: MemoryLocation) -> Result<Buffer> {
        use vk::BufferUsageFlags as U;
        let size = size.max(16).next_multiple_of(16);
        unsafe {
            let raw = self.dev.create_buffer(
                &vk::BufferCreateInfo::default().size(size).usage(
                    U::STORAGE_BUFFER
                        | U::TRANSFER_DST
                        | U::TRANSFER_SRC
                        | U::INDIRECT_BUFFER
                        | U::INDEX_BUFFER
                        | U::SHADER_DEVICE_ADDRESS
                        | U::ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_KHR
                        | U::ACCELERATION_STRUCTURE_STORAGE_KHR,
                ),
                None,
            )?;
            let mut req = self.dev.get_buffer_memory_requirements(raw);
            req.alignment = req.alignment.max(256);
            let alloc = self
                .alloc
                .lock()
                .allocate(&AllocationCreateDesc {
                    name,
                    requirements: req,
                    location,
                    linear: true,
                    allocation_scheme: AllocationScheme::GpuAllocatorManaged,
                })
                .with_context(|| format!("Buffer '{name}' with {} MB does not fit into memory", size >> 20))?;
            self.dev.bind_buffer_memory(raw, alloc.memory(), alloc.offset())?;
            let addr = self.dev.get_buffer_device_address(&vk::BufferDeviceAddressInfo::default().buffer(raw));
            Ok(Buffer { raw, addr, size, alloc: Some(alloc) })
        }
    }
    pub fn gpu_buffer(&self, name: &str, size: u64) -> Result<Buffer> {
        self.buffer(name, size, MemoryLocation::GpuOnly)
    }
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

    pub fn image(&self, d: &ImageDesc) -> Result<Image> {
        unsafe {
            let is3d = d.size[2] > 1;
            // Speicherbilder kennen kein sRGB: geschrieben wird durch eine lineare Sicht, gelesen wie gewohnt
            let store = if d.usage.contains(vk::ImageUsageFlags::STORAGE) && d.format == vk::Format::R8G8B8A8_SRGB {
                vk::Format::R8G8B8A8_UNORM
            } else {
                d.format
            };
            let two = store != d.format;
            let raw = self.dev.create_image(
                &vk::ImageCreateInfo::default()
                    .flags(if two {
                        vk::ImageCreateFlags::MUTABLE_FORMAT | vk::ImageCreateFlags::EXTENDED_USAGE
                    } else {
                        Default::default()
                    })
                    .image_type(if is3d { vk::ImageType::TYPE_3D } else { vk::ImageType::TYPE_2D })
                    .format(d.format)
                    .extent(vk::Extent3D { width: d.size[0], height: d.size[1], depth: d.size[2] })
                    .mip_levels(d.mips)
                    .array_layers(d.layers)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(d.usage),
                None,
            )?;
            let req = self.dev.get_image_memory_requirements(raw);
            let alloc = self
                .alloc
                .lock()
                .allocate(&AllocationCreateDesc {
                    name: d.name,
                    requirements: req,
                    location: MemoryLocation::GpuOnly,
                    linear: false,
                    allocation_scheme: AllocationScheme::GpuAllocatorManaged,
                })
                .with_context(|| format!("Image '{}' {:?} does not fit into memory", d.name, d.size))?;
            self.dev.bind_image_memory(raw, alloc.memory(), alloc.offset())?;
            let aspect = if d.usage.contains(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT) {
                vk::ImageAspectFlags::DEPTH
            } else {
                vk::ImageAspectFlags::COLOR
            };
            let vt = match (is3d, d.layers) {
                (true, _) => vk::ImageViewType::TYPE_3D,
                (_, 1) => vk::ImageViewType::TYPE_2D,
                _ => vk::ImageViewType::TYPE_2D_ARRAY,
            };
            let mk = |mip: u32, n: u32, format: vk::Format| {
                let mut only = vk::ImageViewUsageCreateInfo::default().usage(if format == store {
                    d.usage
                } else {
                    d.usage & !vk::ImageUsageFlags::STORAGE
                });
                self.dev.create_image_view(
                    &vk::ImageViewCreateInfo::default()
                        .push_next(&mut only)
                        .image(raw)
                        .view_type(vt)
                        .format(format)
                        .subresource_range(vk::ImageSubresourceRange {
                            aspect_mask: aspect,
                            base_mip_level: mip,
                            level_count: n,
                            base_array_layer: 0,
                            layer_count: d.layers,
                        }),
                    None,
                )
            };
            let view = mk(0, d.mips, d.format)?;
            let tex = self.sampled.lock().get();
            let layout = if aspect == vk::ImageAspectFlags::DEPTH {
                vk::ImageLayout::DEPTH_READ_ONLY_OPTIMAL
            } else {
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
            };
            self.write_image(0, tex, vk::DescriptorType::SAMPLED_IMAGE, view, layout);
            let (mut mip_views, mut rw) = (vec![], vec![]);
            if d.usage.contains(vk::ImageUsageFlags::STORAGE) {
                for m in 0..d.mips {
                    let v = mk(m, 1, store)?;
                    let s = self.storage.lock().get();
                    self.write_image(1, s, vk::DescriptorType::STORAGE_IMAGE, v, vk::ImageLayout::GENERAL);
                    mip_views.push(v);
                    rw.push(s);
                }
            }
            Ok(Image {
                raw,
                view,
                mip_views,
                format: d.format,
                size: d.size,
                mips: d.mips,
                aspect,
                tex,
                rw,
                state: AtomicU32::new(Use::Undefined as u32),
                alloc: Some(alloc),
            })
        }
    }

    /// Zusammenhängende Nummern, auch wenn andere Threads gleichzeitig Bilder anlegen.
    pub fn reserve_images(&self, n: u32) -> u32 {
        let mut s = self.sampled.lock();
        s.next += n;
        s.next - n
    }
    /// Ein Bild zusätzlich unter einer festen Nummer eintragen: 0 oder aus `reserve_images`.
    pub fn fixed_image(&self, img: &Image, slot: u32) {
        unsafe {
            self.write_image(
                0,
                slot,
                vk::DescriptorType::SAMPLED_IMAGE,
                img.view,
                vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            )
        };
    }
    unsafe fn write_image(
        &self,
        binding: u32,
        idx: u32,
        ty: vk::DescriptorType,
        view: vk::ImageView,
        layout: vk::ImageLayout,
    ) {
        let info = [vk::DescriptorImageInfo { sampler: vk::Sampler::null(), image_view: view, image_layout: layout }];
        unsafe {
            self.dev.update_descriptor_sets(
                &[vk::WriteDescriptorSet::default()
                    .dst_set(self.set)
                    .dst_binding(binding)
                    .dst_array_element(idx)
                    .descriptor_type(ty)
                    .image_info(&info)],
                &[],
            );
        }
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
            crate::cmd::transition(d, c, img, Use::CopyDst);
            d.cmd_copy_buffer_to_image(c, s.raw, img.raw, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &regions);
            crate::cmd::transition(d, c, img, Use::Sampled);
        })?;
        self.destroy_buffer(s);
        Ok(())
    }

    /// Einmal-Befehle sofort ausführen und warten. Nur zum Laden gedacht.
    pub fn immediate(&self, f: impl FnOnce(&ash::Device, vk::CommandBuffer)) -> Result<()> {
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
            f(d, c);
            let mb = [vk::MemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
                .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)];
            d.cmd_pipeline_barrier2(c, &vk::DependencyInfo::default().memory_barriers(&mb));
            d.end_command_buffer(c)?;
            let fence = d.create_fence(&Default::default(), None)?;
            let ci = [vk::CommandBufferSubmitInfo::default().command_buffer(c)];
            {
                let _q = self.queue_lock.lock();
                d.queue_submit2(self.queue, &[vk::SubmitInfo2::default().command_buffer_infos(&ci)], fence)?;
            }
            d.wait_for_fences(&[fence], true, u64::MAX)?;
            d.destroy_fence(fence, None);
            d.free_command_buffers(*pool, &[c]);
        }
        Ok(())
    }

    pub fn destroy_buffer(&self, mut b: Buffer) {
        if let Some(a) = b.alloc.take() {
            self.garbage.lock().push(Garbage::Buffer(b.raw, a));
        }
    }
    pub fn destroy_image(&self, mut i: Image) {
        if let Some(a) = i.alloc.take() {
            let mut v = std::mem::take(&mut i.mip_views);
            v.push(i.view);
            self.garbage.lock().push(Garbage::Image(i.raw, v, a, i.tex, std::mem::take(&mut i.rw)));
        }
    }
    pub(crate) fn destroy_pipeline(&self, p: vk::Pipeline) {
        self.garbage.lock().push(Garbage::Pipeline(p));
    }

    /// Alles Weggeworfene sofort freigeben. Nur zwischen zwei Bildern aufrufen.
    pub fn flush(&self) {
        self.wait_idle();
        let g = std::mem::take(&mut *self.garbage.lock());
        self.collect(g);
    }
    fn collect(&self, g: Vec<Garbage>) {
        unsafe {
            for g in g {
                match g {
                    Garbage::Buffer(b, a) => {
                        self.dev.destroy_buffer(b, None);
                        let _ = self.alloc.lock().free(a);
                    }
                    Garbage::Image(i, v, a, tex, rw) => {
                        for v in v {
                            self.dev.destroy_image_view(v, None);
                        }
                        self.dev.destroy_image(i, None);
                        let _ = self.alloc.lock().free(a);
                        self.sampled.lock().free.push(tex);
                        self.storage.lock().free.extend(rw);
                    }
                    Garbage::Pipeline(p) => self.dev.destroy_pipeline(p, None),
                    Garbage::Accel(a) => self.accel.destroy_acceleration_structure(a, None),
                }
            }
        }
    }

    /// Wartet auf den ältesten Frame, räumt auf und liest dessen Zeitmessung.
    pub(crate) fn begin_frame_data(&self) -> Result<usize> {
        let idx = (self.frame.load(Ordering::Relaxed) % FRAMES as u64) as usize;
        let mut f = self.frames[idx].lock();
        unsafe {
            self.dev.wait_semaphores(
                &vk::SemaphoreWaitInfo::default().semaphores(&[self.timeline]).values(&[f.value]),
                u64::MAX,
            )?;
            if !f.scopes.is_empty() {
                let n = f.scopes.iter().map(|s| s.2 + 1).max().unwrap();
                let mut t = vec![0u64; n as usize];
                if self.dev.get_query_pool_results(f.queries, 0, &mut t, vk::QueryResultFlags::TYPE_64).is_ok() {
                    *self.timings.lock() = f
                        .scopes
                        .iter()
                        .map(|(n, a, b)| {
                            (
                                n.clone(),
                                ((t[*b as usize].saturating_sub(t[*a as usize])) as f64
                                    * self.limits.timestamp_ns
                                    * 1e-6) as f32,
                            )
                        })
                        .collect();
                }
                f.scopes.clear();
            }
            self.dev.reset_query_pool(f.queries, 0, MAX_QUERIES);
            self.dev.reset_command_pool(f.pool, vk::CommandPoolResetFlags::empty())?;
        }
        let old = std::mem::take(&mut f.garbage);
        // Neuer Müll gehört zu allen bisher abgeschickten Frames und wird erst in FRAMES Runden frei.
        f.garbage = std::mem::take(&mut *self.garbage.lock());
        self.ring_pos.store(0, Ordering::Relaxed);
        drop(f);
        self.collect(old);
        Ok(idx)
    }

    /// Speicher nach Namen: (Name, Anzahl, Bytes), größter zuerst.
    pub fn memory_by_name(&self) -> Vec<(String, u32, u64)> {
        let mut m = std::collections::HashMap::<String, (u32, u64)>::new();
        let r = self.alloc.lock().generate_report();
        for a in &r.allocations {
            let e = m.entry(a.name.clone()).or_default();
            *e = (e.0 + 1, e.1 + a.size);
        }
        m.insert("(unused reserve)".into(), (1, r.total_capacity_bytes - r.total_allocated_bytes));
        let mut v: Vec<_> = m.into_iter().map(|(n, (c, b))| (n, c, b)).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.2));
        v
    }

    /// Belegter und erlaubter Grafikspeicher in Bytes.
    pub fn memory(&self) -> (u64, u64) {
        if !self.mem_budget {
            return (0, self.limits.vram);
        }
        unsafe {
            let mut b = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
            let mut p = vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut b);
            self.instance.get_physical_device_memory_properties2(self.phys, &mut p);
            let mp = p.memory_properties;
            let i = mp
                .memory_heaps_as_slice()
                .iter()
                .enumerate()
                .filter(|(_, h)| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
                .max_by_key(|(_, h)| h.size)
                .map(|(i, _)| i)
                .unwrap_or(0);
            (b.heap_usage[i], b.heap_budget[i])
        }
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
/// Speicherort für Daten, die die CPU zurückliest.
pub fn gpu_location_readback() -> MemoryLocation {
    MemoryLocation::GpuToCpu
}
