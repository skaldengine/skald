//! Aufnehmen: Strahlen gegen ein einzelnes Modell in einer eigenen kleinen Welt. Gegenstück: shaders/portrait_bake.slang
use super::{EDGE, Job, Sheet};
use crate::{
    frame::mips::mips,
    gpu_types::{FrameGpu, InstanceGpu, rows},
    res::Resources,
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Mat4;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance, vk};

/// So viele Teile hat ein Baum höchstens. Mehr sieht man ihm in dieser Größe nicht an
pub(super) const PARTS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BakePush {
    f: u64,
    world: u64,
    ball: [f32; 4],
    color: u32,
    shape: u32,
    inner: u32,
    pic: u32,
}

/// Die Welt und der Speicher, in dem sie entsteht
pub(super) fn world(gpu: &Gpu) -> Result<(Accel, Buffer)> {
    let accel = gpu.tlas(PARTS as u32)?;
    let scratch = gpu.gpu_buffer("portrait scratch", accel.scratch + 256)?;
    Ok((accel, scratch))
}

pub(super) fn record(
    cmd: &Cmd,
    pipe: vk::Pipeline,
    (accel, scratch): &(Accel, Buffer),
    res: &Resources,
    s: &Sheet,
    j: &Job,
    data: &FrameGpu,
) {
    let (m, still) = (&res.meshes[s.mesh as usize], rows(&Mat4::IDENTITY));
    let parts = s.parts.iter().filter_map(|(_, p)| m.rays[*p as usize].ray.as_ref()).take(PARTS);
    let (mut table, mut inside) = (vec![], vec![]);
    for (k, r) in parts.enumerate() {
        table.push(InstanceGpu {
            m: still,
            p: still,
            mesh: s.mesh,
            scale: 1.0,
            glow: 1.0,
            lod_bias: 1.0,
            channels: 1,
            materials: m.gpu.materials,
            rays: r.data.addr,
            ..InstanceGpu::zeroed()
        });
        inside.push(TlasInstance::new(bytemuck::cast(still), k as u32, 0xff, r.blas.addr, false));
    }
    let f = cmd.data(&[FrameGpu { instances: cmd.data(&table), thin: 0, ..*data }]);
    cmd.barrier();
    cmd.build_tlas(accel, scratch, &inside);
    cmd.barrier();
    let all = s.images.each_ref();
    cmd.storage(&all);
    let [color, shape, inner] = all.map(|i| i.rw[0]);
    for pic in j.first..j.first + j.count {
        let push = BakePush { f, world: accel.addr, ball: s.gpu.ball, color, shape, inner, pic };
        cmd.dispatch(pipe, &push, [EDGE.div_ceil(8), EDGE.div_ceil(8), 1]);
    }
    if j.first + j.count == super::SIDE * super::SIDE {
        all.iter().for_each(|i| mips(cmd, i));
    }
    cmd.sampled(&all);
}
