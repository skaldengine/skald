use crate::{gpu_types::RayPartGpu, res::GpuMesh};
use anyhow::Result;
use glam::{Mat4, Vec3};
use skald_asset::Model;
use skald_gpu::{Accel, BlasGeo, Buffer, Loader};

pub struct RayGpu {
    pub blas: Accel,
    pub data: Buffer,
}
impl RayGpu {
    pub fn bytes(&self) -> u64 {
        self.blas.buf.size + self.data.size
    }
    pub fn build(l: &mut Loader, m: &Model, parts: &[u32], once: bool) -> Result<Vec<Self>> {
        if parts.is_empty() {
            return Ok(vec![]);
        }
        let all: Vec<_> = parts.iter().map(|p| m.part(*p as usize)).collect::<Result<_>>()?;
        let (mut raw, mut at) = (vec![], vec![]);
        for p in &all {
            let from = raw.len();
            raw.extend_from_slice(bytemuck::cast_slice::<_, u8>(&p.places(&m.grid)));
            let mid = raw.len();
            p.tris.iter().flat_map(|t| t.v).for_each(|i| raw.extend((i as u32).to_le_bytes()));
            at.push((from as u64, mid as u64));
        }
        let tmp = l.buffer("ray build", &raw)?;
        let geo = |(p, (v, i)): (&skald_asset::RayPart, &(u64, u64))| BlasGeo {
            vertices: tmp.addr + v,
            stride: 12,
            vertex_count: p.corners.len() as u32,
            indices: tmp.addr + i,
            tris: p.tris.len() as u32,
            opaque: p.card == 0.0,
            once,
        };
        let blas = l.blas(&all.iter().zip(&at).map(geo).collect::<Vec<_>>())?;
        l.free(tmp);
        let bodies: Vec<Vec<u8>> = all
            .iter()
            .zip(parts)
            .map(|(p, n)| {
                let (verts, tris) = (p.corners.len() as u32, p.tris.len() as u32);
                let head = RayPartGpu { uv: p.uv, verts, tris, error: error_of(m, *n), pad: 0 };
                [bytemuck::bytes_of(&head), &p.bytes()].concat()
            })
            .collect();
        let data = l.buffers("ray part", &bodies.iter().map(|b| &b[..]).collect::<Vec<_>>())?;
        Ok(blas.into_iter().zip(data).map(|(blas, data)| Self { blas, data }).collect())
    }
}

pub fn error_of(m: &Model, part: u32) -> f32 {
    m.levels.iter().rev().find(|l| l.first <= part).map_or(0.0, |l| l.error)
}

#[derive(Default)]
pub struct Slot {
    pub ray: Option<RayGpu>,
    pub ordered: bool,
    pub used: u64,
}

fn allowed(d: f32) -> f32 {
    0.0025 + 0.0007 * d.max(0.0)
}

pub fn choose(
    g: &GpuMesh,
    x: &Mat4,
    scale: f32,
    cam: Vec3,
    rough: f32,
    use_: &mut dyn FnMut(u32),
    want: &mut dyn FnMut(u32, f32),
) {
    let Some(m) = &g.model else { return };
    let levels = &m.levels;
    if levels.is_empty() {
        return;
    }
    let here = x.inverse().transform_point3(cam);
    let level = |min: Vec3, max: Vec3| {
        let d = here.distance(here.clamp(min, max)) * scale;
        let e = allowed(d) * rough;
        (levels.iter().rposition(|l| l.error * scale <= e).unwrap_or(0), d)
    };
    let split = levels.iter().take_while(|l| l.count > 1).count().max(1);
    let (whole, d) = level(g.min, g.max);
    if whole >= split || levels[0].count == 1 {
        let near = (whole..levels.len()).find(|l| g.rays[levels[*l].first as usize].ray.is_some());
        if near != Some(whole) {
            want(levels[whole].first, 1.0 / (1.0 + d));
        }
        near.into_iter().for_each(|l| use_(levels[l].first));
        return;
    }
    for c in 0..levels[0].count {
        let p = &m.parts[(levels[0].first + c) as usize];
        let q = &m.parts[(levels[split - 1].first + c) as usize];
        let (fine, d) = level(Vec3::from(p.min).min(q.min.into()), Vec3::from(p.max).max(q.max.into()));
        let fine = fine.min(split - 1);
        let id = |l: usize| levels[l].first + c;
        let full = |l: usize| m.parts[id(l) as usize].tris > 0;
        let has = |l: &usize| !full(*l) || g.rays[id(*l) as usize].ray.is_some();
        let near = (fine..split - 1).find(has).or_else(|| (0..fine).rev().find(has)).or(Some(split - 1));
        if near != Some(fine) {
            want(id(fine), 1.0 / (1.0 + d));
        }
        near.filter(|l| full(*l)).into_iter().for_each(|l| use_(id(l)));
    }
}

pub fn fixed(m: &Model) -> Vec<u32> {
    let split = m.levels.iter().take_while(|l| l.count > 1).count();
    let last = m.levels.len().saturating_sub(1);
    let mut all: Vec<u32> = vec![];
    for (k, l) in m.levels.iter().enumerate() {
        if k == last || k + 1 == split || split == 0 && l.tris <= 2_000 {
            all.extend((l.first..l.first + l.count).filter(|p| m.parts[*p as usize].tris > 0));
        }
    }
    all
}
