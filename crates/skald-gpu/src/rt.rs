use crate::{Buffer, Cmd, Gpu, device::Garbage};
use anyhow::Result;
use ash::vk;

pub struct Accel {
    pub raw: vk::AccelerationStructureKHR,
    pub addr: u64,
    pub buf: Buffer,
    pub scratch: u64,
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
}
impl BlasGeo {
    fn vk(&self) -> vk::AccelerationStructureGeometryKHR<'static> {
        vk::AccelerationStructureGeometryKHR::default()
            .geometry_type(vk::GeometryTypeKHR::TRIANGLES)
            .flags(if self.opaque { vk::GeometryFlagsKHR::OPAQUE } else { vk::GeometryFlagsKHR::empty() })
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

const DYNAMIC: vk::BuildAccelerationStructureFlagsKHR = vk::BuildAccelerationStructureFlagsKHR::from_raw(
    vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_BUILD.as_raw()
        | vk::BuildAccelerationStructureFlagsKHR::ALLOW_UPDATE.as_raw(),
);

impl Gpu {
    fn accel_new(
        &self,
        ty: vk::AccelerationStructureTypeKHR,
        geo: &[vk::AccelerationStructureGeometryKHR],
        count: u32,
        flags: vk::BuildAccelerationStructureFlagsKHR,
    ) -> Result<Accel> {
        unsafe {
            let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
                .ty(ty)
                .flags(flags)
                .mode(vk::BuildAccelerationStructureModeKHR::BUILD)
                .geometries(geo);
            let mut s = vk::AccelerationStructureBuildSizesInfoKHR::default();
            self.accel.get_acceleration_structure_build_sizes(
                vk::AccelerationStructureBuildTypeKHR::DEVICE,
                &info,
                &[count],
                &mut s,
            );
            let buf = self.gpu_buffer("accel", s.acceleration_structure_size)?;
            let raw = self.accel.create_acceleration_structure(
                &vk::AccelerationStructureCreateInfoKHR::default()
                    .buffer(buf.raw)
                    .size(s.acceleration_structure_size)
                    .ty(ty),
                None,
            )?;
            let addr = self.accel.get_acceleration_structure_device_address(
                &vk::AccelerationStructureDeviceAddressInfoKHR::default().acceleration_structure(raw),
            );
            Ok(Accel {
                raw,
                addr,
                buf,
                scratch: s.build_scratch_size.max(s.update_scratch_size) + self.limits.scratch_align,
            })
        }
    }

    /// Viele statische BLAS in Stapeln bauen und anschließend verdichten.
    pub fn build_blas(&self, geos: &[BlasGeo]) -> Result<Vec<Accel>> {
        let flags = vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE
            | vk::BuildAccelerationStructureFlagsKHR::ALLOW_COMPACTION;
        let blas = vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL;
        let mut out = Vec::with_capacity(geos.len());
        // In kleinen Gruppen bauen: die noch nicht verdichteten Fassungen brauchen kurzzeitig viel Speicher
        let mut groups: Vec<&[BlasGeo]> = vec![];
        let (mut from, mut tris) = (0, 0u64);
        for (i, g) in geos.iter().enumerate() {
            tris += g.tris as u64;
            if tris > 500_000 || i + 1 - from >= 32 || i + 1 == geos.len() {
                groups.push(&geos[from..=i]);
                (from, tris) = (i + 1, 0);
            }
        }
        for batch in groups {
            let vkg: Vec<_> = batch.iter().map(|g| [g.vk()]).collect();
            let fresh: Vec<Accel> =
                batch.iter().zip(&vkg).map(|(g, v)| self.accel_new(blas, v, g.tris, flags)).collect::<Result<_>>()?;
            let scratch = self.gpu_buffer("blas scratch", fresh.iter().map(|a| a.scratch).max().unwrap())?;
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
                    vk::AccessFlags2::ACCELERATION_STRUCTURE_READ_KHR
                        | vk::AccessFlags2::ACCELERATION_STRUCTURE_WRITE_KHR,
                )];
            self.immediate(|d, c| unsafe {
                for ((a, v), g) in fresh.iter().zip(&vkg).zip(batch) {
                    let info = vk::AccelerationStructureBuildGeometryInfoKHR::default()
                        .ty(blas)
                        .flags(flags)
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
            let small: Vec<Accel> = sizes
                .iter()
                .map(|s| unsafe {
                    let buf = self.gpu_buffer("blas", *s)?;
                    let raw = self.accel.create_acceleration_structure(
                        &vk::AccelerationStructureCreateInfoKHR::default().buffer(buf.raw).size(*s).ty(blas),
                        None,
                    )?;
                    let addr = self.accel.get_acceleration_structure_device_address(
                        &vk::AccelerationStructureDeviceAddressInfoKHR::default().acceleration_structure(raw),
                    );
                    Ok(Accel { raw, addr, buf, scratch: 0 })
                })
                .collect::<Result<_>>()?;
            self.immediate(|_, c| unsafe {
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
            for a in fresh {
                self.destroy_accel(a);
            }
            self.destroy_buffer(scratch);
            out.extend(small);
            self.flush();
        }
        Ok(out)
    }
    /// BLAS für verformbare Netze: wird jeden Frame mit [`Cmd::build_dynamic`] angepasst.
    pub fn dynamic_blas(&self, g: &BlasGeo) -> Result<Accel> {
        self.accel_new(vk::AccelerationStructureTypeKHR::BOTTOM_LEVEL, &[g.vk()], g.tris, DYNAMIC)
    }
    pub fn tlas(&self, max: u32) -> Result<Accel> {
        let g = [tlas_geo(0)];
        self.accel_new(
            vk::AccelerationStructureTypeKHR::TOP_LEVEL,
            &g,
            max,
            vk::BuildAccelerationStructureFlagsKHR::PREFER_FAST_TRACE,
        )
    }
    pub fn bind_tlas(&self, slot: u32, a: &Accel) {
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
    pub fn destroy_accel(&self, a: Accel) {
        self.garbage.lock().push(Garbage::Accel(a.raw));
        self.destroy_buffer(a.buf);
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
}

impl Cmd {
    /// Der dritte Wert je Eintrag: ganz neu bauen. Sonst nur anpassen, das kostet einen Bruchteil,
    /// setzt aber einen früheren Bau voraus und wird bei großen Bewegungen mit der Zeit ungenauer.
    pub fn build_dynamic(&self, items: &[(&Accel, BlasGeo, bool)], scratch: &Buffer) {
        // Was nicht auf einmal in den Zwischenspeicher passt, läuft in mehreren Schüben
        let (al, base) = (self.gpu.limits.scratch_align, scratch.addr.next_multiple_of(self.gpu.limits.scratch_align));
        let mut rest = items;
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
            self.build_batch(now, base);
            rest = later;
            if !rest.is_empty() {
                self.barrier();
            }
        }
    }
    fn build_batch(&self, items: &[(&Accel, BlasGeo, bool)], base: u64) {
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
        unsafe { self.gpu.accel.cmd_build_acceleration_structures(self.raw, &infos, &r) };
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
        unsafe { self.gpu.accel.cmd_build_acceleration_structures(self.raw, &[info], &[&r]) };
    }
}
