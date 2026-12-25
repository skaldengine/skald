//! Raytracing-Strukturen: gemeinsame Beschreibung, Anlegen und Wegwerfen.
mod boxes;
mod dynamic;
mod fixed;
mod world;

pub use world::TlasInstance;

use crate::{
    Buffer, Gpu,
    device::{Bin, Garbage},
};
use anyhow::Result;
use ash::vk;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub struct Accel {
    pub raw: vk::AccelerationStructureKHR,
    pub addr: u64,
    pub buf: Buffer,
    pub scratch: u64,
    /// Womit sie gebaut wird: Eine Anpassung muss dasselbe nennen
    flags: vk::BuildAccelerationStructureFlagsKHR,
    /// So oft wurde diese Welt gebaut oder angepasst, siehe [`Self::turns`]
    turns: AtomicU64,
    pub(crate) bin: Bin,
}
impl Accel {
    fn none(bin: &Bin) -> Self {
        let raw = vk::Buffer::null();
        Self {
            raw: vk::AccelerationStructureKHR::null(),
            addr: 0,
            buf: Buffer { raw, addr: 0, size: 0, alloc: None, bin: bin.clone() },
            scratch: 0,
            flags: vk::BuildAccelerationStructureFlagsKHR::empty(),
            turns: AtomicU64::new(0),
            bin: bin.clone(),
        }
    }
    /// Zählt bei jedem Bau dieser Welt weiter. Steht sie noch da, wo man sie verließ, hat kein anderer etwas eingetragen
    pub fn turns(&self) -> u64 {
        self.turns.load(Relaxed)
    }
}
/// Erst die Struktur, danach fällt der Buffer, in dem sie liegt
impl Drop for Accel {
    fn drop(&mut self) {
        if self.raw != vk::AccelerationStructureKHR::null() {
            self.bin.lock().push(Garbage::Accel(self.raw));
        }
    }
}

/// Dreiecksnetz für Raytracing. Positionen als f32x3, Indizes als u32.
#[derive(Clone, Copy, Debug)]
pub struct BlasGeo {
    pub vertices: u64,
    pub stride: u64,
    pub vertex_count: u32,
    pub indices: u64,
    pub tris: u32,
    pub opaque: bool,
    /// Jedes Dreieck meldet sich je Strahl nur einmal. Glas rechnet sonst doppelt
    pub once: bool,
}
impl BlasGeo {
    fn vk(&self) -> vk::AccelerationStructureGeometryKHR<'static> {
        vk::AccelerationStructureGeometryKHR::default()
            .geometry_type(vk::GeometryTypeKHR::TRIANGLES)
            .flags(
                if self.opaque { vk::GeometryFlagsKHR::OPAQUE } else { vk::GeometryFlagsKHR::empty() }
                    | if self.once {
                        vk::GeometryFlagsKHR::NO_DUPLICATE_ANY_HIT_INVOCATION
                    } else {
                        vk::GeometryFlagsKHR::empty()
                    },
            )
            .geometry(vk::AccelerationStructureGeometryDataKHR {
                triangles: vk::AccelerationStructureGeometryTrianglesDataKHR::default()
                    .vertex_format(vk::Format::R32G32B32_SFLOAT)
                    .vertex_data(vk::DeviceOrHostAddressConstKHR { device_address: self.vertices })
                    .vertex_stride(self.stride)
                    .max_vertex(self.vertex_count.saturating_sub(1))
                    .index_type(vk::IndexType::UINT32)
                    .index_data(vk::DeviceOrHostAddressConstKHR { device_address: self.indices }),
            })
    }
}

impl Gpu {
    fn accel_new(
        &self,
        ty: vk::AccelerationStructureTypeKHR,
        geo: &[vk::AccelerationStructureGeometryKHR],
        count: u32,
        flags: vk::BuildAccelerationStructureFlagsKHR,
    ) -> Result<Accel> {
        let Some(rt) = &self.accel else { return Ok(Accel::none(&self.garbage)) };
        if ty == vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL {
            self.new_mesh();
        }
        unsafe {
            let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
                .ty(ty)
                .flags(flags)
                .mode(vk::BuildAccelerationStructureModeKHR::BUILD)
                .geometries(geo);
            let mut s = vk::AccelerationStructureBuildSizesInfoKHR::default();
            rt.get_acceleration_structure_build_sizes(
                vk::AccelerationStructureBuildTypeKHR::DEVICE,
                &info,
                &[count],
                &mut s,
            );
            let buf = self.gpu_buffer("accel", s.acceleration_structure_size)?;
            let raw = rt.create_acceleration_structure(
                &vk::AccelerationStructureCreateInfoKHR::default()
                    .buffer(buf.raw)
                    .size(s.acceleration_structure_size)
                    .ty(ty),
                None,
            )?;
            let addr = rt.get_acceleration_structure_device_address(
                &vk::AccelerationStructureDeviceAddressInfoKHR::default().acceleration_structure(raw),
            );
            Ok(Accel {
                raw,
                addr,
                buf,
                scratch: s.build_scratch_size.max(s.update_scratch_size) + self.limits.scratch_align,
                flags,
                turns: AtomicU64::new(0),
                bin: self.garbage.clone(),
            })
        }
    }
    /// Zählt weiter, sobald irgendein Raytracing-Netz entsteht, neu gebaut oder angepasst wird. Eine Welt merkt sich,
    /// wie groß ihre Netze waren: Nur solange diese Zahl steht, gilt sie noch. Auch ein neues Netz an der Adresse eines
    /// alten fällt so auf
    pub fn meshes_built(&self) -> u64 {
        self.meshes_built.load(Relaxed)
    }
    fn new_mesh(&self) {
        self.meshes_built.fetch_add(1, Relaxed);
    }
    /// Sofort freigeben: nur für Netze, die kein Bild mehr benutzt
    fn free_accels(&self, all: Vec<Accel>) {
        for mut a in all {
            self.collect(vec![Garbage::Accel(std::mem::take(&mut a.raw))]);
            if let Some(m) = a.buf.alloc.take() {
                self.collect(vec![Garbage::Buffer(a.buf.raw, m)]);
            }
        }
    }
    pub fn destroy_accel(&self, a: Accel) {
        drop(a);
    }
}
