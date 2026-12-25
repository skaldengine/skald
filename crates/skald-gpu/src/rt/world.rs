//! Die Raytracing-Welt: ein Eintrag je Ding. Neu gebaut oder angepasst wird sie nur, wenn sich etwas geändert hat.
use super::Accel;
use crate::{Buffer, Cmd, Gpu};
use anyhow::Result;
use ash::vk;
use std::sync::{Arc, atomic::Ordering::Relaxed};

/// Speicherlayout wie VkAccelerationStructureInstanceKHR.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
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
    /// Derselbe Eintrag, höchstens an einem anderen Ort
    pub fn is_same(&self, o: &Self) -> bool {
        (self.id_mask, self.sbt_flags, self.blas) == (o.id_mask, o.sbt_flags, o.blas)
    }
}

const FAST: vk::BuildAccelerationStructureFlagsKHR = vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE;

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
    /// derselben Karte, Spiel und Studio des Editors, teilen sie sich diese eine: Die Bilder laufen nacheinander, und
    /// jeder trägt vor seinem alles neu ein, wenn inzwischen ein anderer dran war, siehe [`Accel::turns`].
    pub fn world(&self, max: u32) -> Result<Arc<Accel>> {
        let mut w = self.world.lock();
        if let Some(a) = &*w {
            return Ok(a.clone());
        }
        let a = Arc::new(self.moving_tlas(max)?);
        if self.accel.is_some() {
            self.bind_tlas(0, &a);
        }
        *w = Some(a.clone());
        Ok(a)
    }
    /// Hat das Bild direkt vor diesem sie gebaut oder geprüft? Nur dann leben alle Netze noch, auf die sie zeigt
    pub fn world_stands(&self) -> bool {
        let n = self.frame_index();
        n > 0 && self.world_at.load(Relaxed) == n
    }
    /// Dieses Bild hat sie gebaut oder nachgesehen, dass darin noch alles stimmt
    pub fn world_checked(&self) {
        self.world_at.store(self.frame_index() + 1, Relaxed);
    }
    /// Eine weitere Welt. Shader erreichen sie über ihre Adresse: Den zweiten Platz im Feld `TLAS` liest Intel falsch.
    pub fn tlas(&self, max: u32) -> Result<Accel> {
        self.accel_new(vk::AccelerationStructureTypeKHR::TOP_LEVEL, &[tlas_geo(0)], max, FAST)
    }
    /// Eine, die sich auch anpassen lässt, siehe [`Cmd::build_tlas_from`]
    pub fn moving_tlas(&self, max: u32) -> Result<Accel> {
        let flags = FAST | vk::BuildAccelerationStructureFlagsKHR::ALLOW_UPDATE;
        self.accel_new(vk::AccelerationStructureTypeKHR::TOP_LEVEL, &[tlas_geo(0)], max, flags)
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
    pub fn build_tlas(&self, a: &Accel, scratch: &Buffer, inst: &[TlasInstance]) {
        self.build_tlas_from(a, scratch, (self.data(inst), inst.len() as u32), false);
    }
    /// `from`: Adresse der Einträge und wie viele. `refit`: nur anpassen. Dafür muss die Welt mit
    /// [`Gpu::moving_tlas`] angelegt und mit ebenso vielen Einträgen gebaut sein, die auf dieselben Netze zeigen
    pub fn build_tlas_from(&self, a: &Accel, scratch: &Buffer, from: (u64, u32), refit: bool) {
        use vk::BuildAccelerationStructureModeKHR as Mode;
        a.turns.fetch_add(1, Relaxed);
        let g = [tlas_geo(from.0)];
        let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
            .ty(vk::AccelerationStructureTypeKHR::TOP_LEVEL)
            .flags(a.flags)
            .mode(if refit { Mode::UPDATE } else { Mode::BUILD })
            .src_acceleration_structure(if refit { a.raw } else { vk::AccelerationStructureKHR::null() })
            .geometries(&g)
            .dst_acceleration_structure(a.raw)
            .scratch_data(vk::DeviceOrHostAddressKHR {
                device_address: scratch.addr.next_multiple_of(self.gpu.limits.scratch_align),
            });
        let r = [vk::AccelerationStructureBuildRangeInfoKHR::default().primitive_count(from.1)];
        if let Ok(rt) = self.gpu.rt() {
            unsafe { rt.cmd_build_acceleration_structures(self.raw(), &[info], &[&r]) };
        }
    }
}
