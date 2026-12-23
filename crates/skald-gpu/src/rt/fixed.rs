//! Raytracing-Netze unbewegter Dinge: beim Laden in Stapeln gebaut und danach verdichtet.
use super::{Accel, BlasGeo};
use crate::{Buffer, Gpu, Loader};
use anyhow::Result;
use ash::vk;

const KIND: vk::AccelerationStructureTypeKHR = vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL;
const FLAGS: vk::BuildAccelerationStructureFlagsKHR = vk::BuildAccelerationStructureFlagsKHR::from_raw(
    vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE.as_raw()
        | vk::BuildAccelerationStructureFlagsKHR::ALLOW_COMPACTION.as_raw(),
);

/// Führt Befehle aus und wartet auf sie
type Run<'a> = &'a dyn Fn(&dyn Fn(&ash::Device, vk::CommandBuffer)) -> Result<()>;

impl Loader {
    /// Ein Netz neben dem laufenden Spiel bauen
    pub fn blas(&self, g: &BlasGeo) -> Result<Accel> {
        let mut v = self.gpu.build_batch(&[*g], &|f| self.run(f))?;
        Ok(v.remove(0))
    }
    /// Mehrere kleine auf einmal
    pub fn blas_all(&self, g: &[BlasGeo]) -> Result<Vec<Accel>> {
        if g.is_empty() { Ok(vec![]) } else { self.gpu.build_batch(g, &|f| self.run(f)) }
    }
}

impl Gpu {
    /// Viele statische BLAS in Stapeln bauen und anschließend verdichten. Nur zwischen zwei Bildern aufrufen.
    pub fn build_blas(&self, geos: &[BlasGeo]) -> Result<Vec<Accel>> {
        let mut out = Vec::with_capacity(geos.len());
        for batch in groups(geos) {
            out.extend(self.build_batch(batch, &|f| self.immediate(f))?);
            self.flush();
        }
        Ok(out)
    }
    /// Ein Stapel: bauen, messen, verdichten
    fn build_batch(&self, batch: &[BlasGeo], run: Run) -> Result<Vec<Accel>> {
        let vkg: Vec<_> = batch.iter().map(|g| [g.vk()]).collect();
        let fresh: Vec<Accel> =
            batch.iter().zip(&vkg).map(|(g, v)| self.accel_new(KIND, v, g.tris, FLAGS)).collect::<Result<_>>()?;
        let scratch = self.gpu_buffer("blas scratch", fresh.iter().map(|a| a.scratch).max().unwrap())?;
        let sizes = self.build_fresh(batch, &vkg, &fresh, &scratch, run)?;
        let small = self.compact(&fresh, &sizes, run)?;
        // Beide sah nie ein Bild, und die Karte ist mit ihnen fertig
        self.free_accels(fresh);
        self.free_buffer(scratch);
        Ok(small)
    }

    /// Einen Stapel bauen. Rückgabe: wie groß jedes Netz verdichtet wird.
    fn build_fresh(
        &self,
        batch: &[BlasGeo],
        vkg: &[[vk::AccelerationStructureGeometryKHR; 1]],
        fresh: &[Accel],
        scratch: &Buffer,
        run: Run,
    ) -> Result<Vec<u64>> {
        let al = self.limits.scratch_align;
        let q = unsafe {
            self.dev.create_query_pool(
                &vk::QueryPoolCreateInfo::default()
                    .query_type(vk::QueryType::ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR)
                    .query_count(batch.len() as u32),
                None,
            )?
        };
        unsafe { self.dev.reset_query_pool(q, 0, batch.len() as u32) };
        let mb = [vk::MemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::ACCELERATION_STRUCTURE_BUILD_KHR)
            .src_access_mask(vk::AccessFlags2::ACCELERATION_STRUCTURE_WRITE_KHR)
            .dst_stage_mask(vk::PipelineStageFlags2::ACCELERATION_STRUCTURE_BUILD_KHR)
            .dst_access_mask(
                vk::AccessFlags2::ACCELERATION_STRUCTURE_READ_KHR | vk::AccessFlags2::ACCELERATION_STRUCTURE_WRITE_KHR,
            )];
        run(&|d, c| unsafe {
            for ((a, v), g) in fresh.iter().zip(vkg).zip(batch) {
                let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
                    .ty(KIND)
                    .flags(FLAGS)
                    .mode(vk::BuildAccelerationStructureModeKHR::BUILD)
                    .geometries(v)
                    .dst_acceleration_structure(a.raw)
                    .scratch_data(vk::DeviceOrHostAddressKHR { device_address: scratch.addr.next_multiple_of(al) });
                let r = [vk::AccelerationStructureBuildRangeInfoKHR::default().primitive_count(g.tris)];
                self.accel.cmd_build_acceleration_structures(c, &[info], &[&r]);
                d.cmd_pipeline_barrier2(c, &vk::DependencyInfo::default().memory_barriers(&mb));
            }
            let raws: Vec<_> = fresh.iter().map(|a| a.raw).collect();
            self.accel.cmd_write_acceleration_structures_properties(
                c,
                &raws,
                vk::QueryType::ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR,
                q,
                0,
            );
        })?;
        let mut sizes = vec![0u64; batch.len()];
        unsafe {
            self.dev.get_query_pool_results(
                q,
                0,
                &mut sizes,
                vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
            )?
        };
        unsafe { self.dev.destroy_query_pool(q, None) };
        Ok(sizes)
    }

    /// Verdichtete Fassungen anlegen und füllen.
    fn compact(&self, fresh: &[Accel], sizes: &[u64], run: Run) -> Result<Vec<Accel>> {
        let small: Vec<Accel> = sizes
            .iter()
            .map(|s| unsafe {
                let buf = self.gpu_buffer("blas", *s)?;
                let raw = self.accel.create_acceleration_structure(
                    &vk::AccelerationStructureCreateInfoKHR::default().buffer(buf.raw).size(*s).ty(KIND),
                    None,
                )?;
                let addr = self.accel.get_acceleration_structure_device_address(
                    &vk::AccelerationStructureDeviceAddressInfoKHR::default().acceleration_structure(raw),
                );
                Ok(Accel { raw, addr, buf, scratch: 0, bin: self.garbage.clone() })
            })
            .collect::<Result<_>>()?;
        run(&|_, c| unsafe {
            for (a, b) in fresh.iter().zip(&small) {
                self.accel.cmd_copy_acceleration_structure(
                    c,
                    &vk::CopyAccelerationStructureInfoKHR::default()
                        .src(a.raw)
                        .dst(b.raw)
                        .mode(vk::CopyAccelerationStructureModeKHR::COMPACT),
                );
            }
        })?;
        Ok(small)
    }
}

/// In kleinen Gruppen bauen: die noch nicht verdichteten Fassungen brauchen kurzzeitig viel Speicher
fn groups(geos: &[BlasGeo]) -> Vec<&[BlasGeo]> {
    let mut groups: Vec<&[BlasGeo]> = vec![];
    let (mut from, mut tris) = (0, 0u64);
    for (i, g) in geos.iter().enumerate() {
        tris += g.tris as u64;
        if tris > 500_000 || i + 1 - from >= 32 || i + 1 == geos.len() {
            groups.push(&geos[from..=i]);
            (from, tris) = (i + 1, 0);
        }
    }
    groups
}
