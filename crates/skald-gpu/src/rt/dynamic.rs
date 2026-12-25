//! Raytracing-Netze verformbarer Figuren: jedes Bild angepasst oder neu gebaut.
use super::{Accel, BlasGeo};
use crate::{Buffer, Cmd, Gpu};
use anyhow::Result;
use ash::vk;

const DYNAMIC: vk::BuildAccelerationStructureFlagsKHR = vk::BuildAccelerationStructureFlagsKHR::from_raw(
    vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_BUILD.as_raw()
        | vk::BuildAccelerationStructureFlagsKHR::ALLOW_UPDATE.as_raw(),
);

impl Gpu {
    /// BLAS für verformbare Netze: wird jeden Frame mit [`Cmd::build_dynamic`] angepasst.
    pub fn dynamic_blas(&self, g: &BlasGeo) -> Result<Accel> {
        self.accel_new(vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL, &[g.vk()], g.tris, DYNAMIC)
    }
}

impl Cmd {
    /// Der dritte Wert je Eintrag: ganz neu bauen. Sonst nur anpassen, das kostet einen Bruchteil,
    /// setzt aber einen früheren Bau voraus und wird bei großen Bewegungen mit der Zeit ungenauer.
    pub fn build_dynamic(&self, items: &[(&Accel, BlasGeo, bool)], scratch: &Buffer) {
        // Was nicht auf einmal in den Zwischenspeicher passt, läuft in mehreren Schüben
        let (al, base) = (self.gpu.limits.scratch_align, scratch.addr.next_multiple_of(self.gpu.limits.scratch_align));
        let mut rest = items;
        if !items.is_empty() {
            self.gpu.new_mesh();
        }
        while !rest.is_empty() {
            let mut at = base;
            let mut n = 0;
            for (a, _, _) in rest {
                let next = (at + a.scratch).next_multiple_of(al);
                if n > 0 && next > scratch.addr + scratch.size {
                    break;
                }
                (at, n) = (next, n + 1);
            }
            assert!(at <= scratch.addr + scratch.size, "the scratch buffer is too small for a single mesh");
            let (now, later) = rest.split_at(n);
            self.adapt(now, base);
            rest = later;
            if !rest.is_empty() {
                self.barrier();
            }
        }
    }
    fn adapt(&self, items: &[(&Accel, BlasGeo, bool)], base: u64) {
        let al = self.gpu.limits.scratch_align;
        let mut at = base;
        let geos: Vec<_> = items.iter().map(|(_, g, _)| [g.vk()]).collect();
        let ranges: Vec<_> = items
            .iter()
            .map(|(_, g, _)| [vk::AccelerationStructureBuildRangeInfoKHR::default().primitive_count(g.tris)])
            .collect();
        let infos: Vec<_> = items
            .iter()
            .zip(&geos)
            .map(|((a, _, full), g)| {
                let s = at;
                at = (at + a.scratch).next_multiple_of(al);
                vk::AccelerationStructureBuildGeometryInfoKHR::default()
                    .ty(vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL)
                    .flags(DYNAMIC)
                    .mode(if *full {
                        vk::BuildAccelerationStructureModeKHR::BUILD
                    } else {
                        vk::BuildAccelerationStructureModeKHR::UPDATE
                    })
                    .src_acceleration_structure(if *full { vk::AccelerationStructureKHR::null() } else { a.raw })
                    .geometries(g)
                    .dst_acceleration_structure(a.raw)
                    .scratch_data(vk::DeviceOrHostAddressKHR { device_address: s })
            })
            .collect();
        let r: Vec<&[_]> = ranges.iter().map(|r| &r[..]).collect();
        if let Ok(rt) = self.gpu.rt() {
            unsafe { rt.cmd_build_acceleration_structures(self.raw(), &infos, &r) };
        }
    }
}
