//! Ein Würfel von −1 bis 1 als Raytracing-Netz: Strahlen finden damit, in welchen Quadern ein Punkt liegt.
use super::Accel;
use crate::Gpu;
use anyhow::Result;
use ash::vk;

impl Gpu {
    /// Nur beim Start aufrufen, wartet auf die Karte
    pub fn box_blas(&self) -> Result<Accel> {
        let Some(rt) = &self.accel else { return Ok(Accel::none(&self.garbage)) };
        let (ty, flags) =
            (vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL, vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE);
        let b = self.buffer_with("unit box", &[-1f32, -1.0, -1.0, 1.0, 1.0, 1.0])?;
        let geo = [vk::AccelerationStructureGeometryKHR::default().geometry_type(vk::GeometryTypeKHR::AABBS).geometry(
            vk::AccelerationStructureGeometryDataKHR {
                aabbs: vk::AccelerationStructureGeometryAabbsDataKHR::default()
                    .data(vk::DeviceOrHostAddressConstKHR { device_address: b.addr })
                    .stride(24),
            },
        )];
        let a = self.accel_new(ty, &geo, 1, flags)?;
        let scratch = self.gpu_buffer("box scratch", a.scratch)?;
        let at = scratch.addr.next_multiple_of(self.limits.scratch_align);
        self.immediate(|_, c| unsafe {
            let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
                .ty(ty)
                .flags(flags)
                .mode(vk::BuildAccelerationStructureModeKHR::BUILD)
                .geometries(&geo)
                .dst_acceleration_structure(a.raw)
                .scratch_data(vk::DeviceOrHostAddressKHR { device_address: at });
            let r = [vk::AccelerationStructureBuildRangeInfoKHR::default().primitive_count(1)];
            rt.cmd_build_acceleration_structures(c, &[info], &[&r]);
        })?;
        self.destroy_buffer(scratch);
        self.destroy_buffer(b);
        Ok(a)
    }
}
