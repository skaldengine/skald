//! Die Raytracing-Welt: ein Eintrag je Ding, jedes Bild neu gebaut.
use super::Accel;
use crate::{Buffer, Cmd, Gpu};
use anyhow::Result;
use ash::vk;
use std::sync::{Arc, atomic::Ordering};

/// Speicherlayout wie VkAccelerationStructureInstanceKHR.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TlasInstance {
    pub xform: [f32; 12],
    pub id_mask: u32,
    pub sbt_flags: u32,
    pub blas: u64,
}
impl TlasInstance {
    /// `rows`: 3×4-Matrix zeilenweise.
    ///
    /// `solid`: ausgeschnittene Blätter gelten als voll, das spart dem Strahl das Nachsehen in der Textur
    pub fn new(rows: [f32; 12], id: u32, mask: u8, blas: u64, solid: bool) -> Self {
        let f = vk::GeometryInstanceFlagsKHR::TRIANGLE_FACING_CULL_DISABLE
            | if solid { vk::GeometryInstanceFlagsKHR::FORCE_OPAQUE } else { vk::GeometryInstanceFlagsKHR::empty() };
        Self { xform: rows, id_mask: (id & 0xff_ffff) | (mask as u32) << 24, sbt_flags: f.as_raw() << 24, blas }
    }
    /// Jedes Dreieck darf nachgesehen werden, auch wenn das Netz als undurchsichtig gebaut ist
    pub fn open(mut self) -> Self {
        self.sbt_flags |= vk::GeometryInstanceFlagsKHR::FORCE_NO_OPAQUE.as_raw() << 24;
        self
    }
    /// Derselbe Eintrag für eine um `by` spätere Zeile
    pub fn moved(&self, by: u32) -> Self {
        Self { id_mask: self.id_mask + by, ..*self }
    }
}

fn tlas_geo(addr: u64) -> vk::AccelerationStructureGeometryKHR<'static> {
    vk::AccelerationStructureGeometryKHR::default().geometry_type(vk::GeometryTypeKHR::INSTANCES).geometry(
        vk::AccelerationStructureGeometryDataKHR {
            instances: vk::AccelerationStructureGeometryInstancesDataKHR::default()
                .data(vk::DeviceOrHostAddressConstKHR { device_address: addr }),
        },
    )
}

impl Gpu {
    /// Die Welt, in der alle Shader ihre Strahlen suchen (`TLAS[0]`), mit Platz für `max` Dinge. Zeichnen zwei auf
    /// derselben Karte, Spiel und Studio des Editors, teilen sie sich diese eine: Jeder trägt vor seinem Bild alles
    /// neu ein, und die Bilder laufen nacheinander.
    pub fn world(&self, max: u32) -> Result<Arc<Accel>> {
        let mut w = self.world.lock();
        if let Some(a) = &*w {
            return Ok(a.clone());
        }
        let a = Arc::new(self.tlas(max)?);
        self.bind_tlas(0, &a);
        *w = Some(a.clone());
        Ok(a)
    }
    /// Hat das Bild direkt vor diesem sie gebaut? Nur dann leben alle Netze noch, auf die sie zeigt
    pub fn world_stands(&self) -> bool {
        let n = self.frame_index();
        n > 0 && self.world_at.load(Ordering::Relaxed) == n
    }
    /// Eine weitere Welt. Shader erreichen sie über ihre Adresse: Den zweiten Platz im Feld `TLAS` liest Intel falsch.
    pub fn tlas(&self, max: u32) -> Result<Accel> {
        let g = [tlas_geo(0)];
        self.accel_new(
            vk::AccelerationStructureTypeKHR::TOP_LEVEL,
            &g,
            max,
            vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE,
        )
    }
    fn bind_tlas(&self, slot: u32, a: &Accel) {
        let raws = [a.raw];
        let mut w = vk::WriteDescriptorSetAccelerationStructureKHR::default().acceleration_structures(&raws);
        let mut ds = vk::WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(3)
            .dst_array_element(slot)
            .descriptor_type(vk::DescriptorType::ACCELERATION_STRUCTURE_KHR)
            .push_next(&mut w);
        ds.descriptor_count = 1;
        unsafe { self.dev.update_descriptor_sets(&[ds], &[]) };
    }
}

impl Cmd {
    /// Die Welt aus [`Gpu::world`] neu bauen
    pub fn build_world(&self, a: &Accel, scratch: &Buffer, inst: &[TlasInstance]) {
        self.build_tlas(a, scratch, inst);
        self.gpu.world_at.store(self.gpu.frame_index() + 1, Ordering::Relaxed);
    }
    pub fn build_tlas(&self, a: &Accel, scratch: &Buffer, inst: &[TlasInstance]) {
        let g = [tlas_geo(self.data(inst))];
        let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
            .ty(vk::AccelerationStructureTypeKHR::TOP_LEVEL)
            .flags(vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE)
            .mode(vk::BuildAccelerationStructureModeKHR::BUILD)
            .geometries(&g)
            .dst_acceleration_structure(a.raw)
            .scratch_data(vk::DeviceOrHostAddressKHR {
                device_address: scratch.addr.next_multiple_of(self.gpu.limits.scratch_align),
            });
        let r = [vk::AccelerationStructureBuildRangeInfoKHR::default().primitive_count(inst.len() as u32)];
        unsafe { self.gpu.accel.cmd_build_acceleration_structures(self.raw(), &[info], &[&r]) };
    }
}
