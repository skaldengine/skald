//! Buffer: Speicher auf der Grafikkarte, angesprochen über seine Adresse.
use super::{Bin, Extra, Garbage, Gpu};
use anyhow::{Context, Result, ensure};
use ash::vk;
use gpu_allocator::{
    MemoryLocation,
    vulkan::{Allocation, AllocationCreateDesc, AllocationScheme},
};

pub struct Buffer {
    pub raw: vk::Buffer,
    pub addr: u64,
    pub size: u64,
    pub(crate) alloc: Option<Allocation>,
    pub(super) bin: Bin,
}
/// Fällt einer weg, etwa weil das Laden mittendrin scheitert, geht sein Speicher zurück, sobald kein Bild ihn mehr liest
impl Drop for Buffer {
    fn drop(&mut self) {
        if let Some(a) = self.alloc.take() {
            self.bin.lock().push(Garbage::Buffer(self.raw, a));
        }
    }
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

impl Gpu {
    pub fn buffer(&self, name: &str, size: u64, location: MemoryLocation) -> Result<Buffer> {
        self.buffer_for(name, size, location, vk::BufferUsageFlags::empty())
    }
    /// `more`: Verwendung über die übliche hinaus
    pub(crate) fn buffer_for(
        &self,
        name: &str,
        size: u64,
        location: MemoryLocation,
        more: vk::BufferUsageFlags,
    ) -> Result<Buffer> {
        use vk::BufferUsageFlags as U;
        let size = size.max(16).next_multiple_of(16);
        if let Some(r) = &self.role {
            let most = r.limit("max_buffer_size").min(r.limit("max_memory_allocation_size"));
            ensure!(size <= most, "'{name}' with {} MB is larger than {} allows.", size >> 20, self.limits.name);
        }
        unsafe {
            let both = self.families();
            let rays = if self.extras.has(Extra::Rays) {
                U::ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_KHR | U::ACCELERATION_STRUCTURE_STORAGE_KHR
            } else {
                U::empty()
            };
            let raw = self.dev.create_buffer(
                &shared(vk::BufferCreateInfo::default().size(size), &both).usage(
                    more | rays
                        | U::STORAGE_BUFFER
                        | U::TRANSFER_DST
                        | U::TRANSFER_SRC
                        | U::INDIRECT_BUFFER
                        | U::INDEX_BUFFER
                        | U::SHADER_DEVICE_ADDRESS,
                ),
                None,
            )?;
            let mut req = self.dev.get_buffer_memory_requirements(raw);
            req.alignment = req.alignment.max(256);
            let alloc = self
                .allocate(&AllocationCreateDesc {
                    name,
                    requirements: req,
                    location,
                    linear: true,
                    allocation_scheme: AllocationScheme::GpuAllocatorManaged,
                })
                .inspect_err(|_| self.dev.destroy_buffer(raw, None))
                .with_context(|| self.full(format!("'{name}' with {} MB", size >> 20)))?;
            self.dev.bind_buffer_memory(raw, alloc.memory(), alloc.offset())?;
            let addr = self.dev.get_buffer_device_address(&vk::BufferDeviceAddressInfo::default().buffer(raw));
            let mut b = Buffer { raw, addr, size, alloc: Some(alloc), bin: self.garbage.clone() };
            if location == MemoryLocation::GpuToCpu {
                // Die CPU liest hier schon, bevor die Karte zum ersten Mal schrieb. Neuer Speicher ist nicht überall leer
                b.mapped().fill(0);
            }
            Ok(b)
        }
    }
    pub fn gpu_buffer(&self, name: &str, size: u64) -> Result<Buffer> {
        self.buffer(name, size, MemoryLocation::GpuOnly)
    }
}

/// Speicherort für Daten, die nur auf der Durchreise sind: einmal geschrieben, einmal kopiert. Sie liegen im
/// Hauptspeicher, `CpuToGpu` nähme den Grafikspeicher, wo die CPU ganz an ihn herankommt
pub fn gpu_location_transit() -> MemoryLocation {
    MemoryLocation::GpuToCpu
}
/// Von beiden Warteschlangen benutzbar, ohne ihn jedes Mal zu übergeben. Bei Buffern kostet das nichts.
fn shared<'a>(b: vk::BufferCreateInfo<'a>, both: &'a [u32]) -> vk::BufferCreateInfo<'a> {
    if both.len() < 2 { b } else { b.sharing_mode(vk::SharingMode::CONCURRENT).queue_family_indices(both) }
}

/// Speicherort für Daten, die die CPU zurückliest.
pub fn gpu_location_readback() -> MemoryLocation {
    MemoryLocation::GpuToCpu
}
