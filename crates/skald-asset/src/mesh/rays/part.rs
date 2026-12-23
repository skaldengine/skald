//! Ein Teil des Strahlennetzes: seine Ecken im Format der Cluster, dazu Dreiecke mit Nummern in 16 Bit.
use super::cells::Tri;
use crate::mesh::{
    Vertex,
    paged::{Corner, Grid, uv_range},
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::collections::HashMap;

/// Ecken und Material. Gegenstück: `RayTri` in shaders/common.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct RayTri {
    pub v: [u16; 3],
    pub material: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RayPart {
    pub corners: Vec<Corner>,
    pub tris: Vec<RayTri>,
    pub uv: [f32; 4],
    pub min: Vec3,
    pub max: Vec3,
    /// Hat Löcher, die der Strahl nachsehen muss
    pub holes: bool,
}

impl RayPart {
    pub fn new(verts: &[Vertex], tris: &[Tri], g: &Grid, cut: &[bool]) -> Self {
        let all = || tris.iter().flat_map(|t| t.v).map(|i| &verts[i as usize]);
        let uv = if tris.is_empty() { [0.0; 4] } else { uv_range(all().map(|v| v.uv)) };
        let (min, max) = all().fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(v.pos.into()), h.max(v.pos.into())));
        let mut ids: HashMap<[u32; 5], u16> = HashMap::new();
        let mut p = Self { corners: vec![], tris: vec![], uv, min, max, holes: false };
        for t in tris {
            let v = t.v.map(|i| {
                let c = Corner::pack(&verts[i as usize], g, &uv);
                *ids.entry(bytemuck::cast(c)).or_insert_with(|| {
                    p.corners.push(c);
                    (p.corners.len() - 1) as u16
                })
            });
            if v[0] != v[1] && v[1] != v[2] && v[0] != v[2] {
                p.tris.push(RayTri { v, material: t.m as u16 });
                p.holes |= cut.get(t.m as usize) == Some(&true);
            }
        }
        assert!(
            p.corners.len() <= 65536,
            "a part of a ray tracing mesh is too large: {} triangles, {} corners, {min} to {max}",
            tris.len(),
            p.corners.len()
        );
        p
    }
    /// Orte der Ecken, wie der Bau der Strahlenstruktur sie braucht
    pub fn places(&self, g: &Grid) -> Vec<Vec3> {
        self.corners.iter().map(|c| g.place(c.cell())).collect()
    }
    /// Für die Karte: Ecken, dann Dreiecke
    pub fn bytes(&self) -> Vec<u8> {
        let mut b = bytemuck::cast_slice(&self.corners).to_vec();
        b.extend_from_slice(bytemuck::cast_slice(&self.tris));
        b
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        let v = meshopt::encode_vertex_buffer(&self.corners)?;
        let mut out = vec![];
        for n in [self.corners.len(), self.tris.len(), v.len()] {
            out.extend((n as u32).to_le_bytes());
        }
        out.extend(v);
        // Nach Spalten und als Abstand zum Vorgänger, das packt sich viel besser
        let mut col = [vec![], vec![]];
        let mut last = [0u16; 4];
        for t in &self.tris {
            let now = [t.v[0], t.v[1], t.v[2], t.material];
            let from = [last[0], now[0], now[1], last[3]];
            for (n, f) in now.iter().zip(from) {
                let d = n.wrapping_sub(f);
                let z = d << 1 ^ ((d as i16 >> 15) as u16);
                col[0].push(z as u8);
                col[1].push((z >> 8) as u8);
            }
            last = now;
        }
        out.extend(col.concat());
        Ok(zstd::bulk::compress(&out, 9)?)
    }
    /// `info`: Was in den Kopfdaten steht, siehe [`Self::uv`] und die übrigen Felder
    pub fn decode(data: &[u8], uv: [f32; 4], min: Vec3, max: Vec3, holes: bool) -> Result<Self> {
        const BAD: &str = "a ray tracing part of a model is damaged";
        let b = zstd::bulk::decompress(data, 65536 * 24 * 2).context(BAD)?;
        ensure!(b.len() >= 12, BAD);
        let n: [usize; 3] =
            std::array::from_fn(|k| u32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap()) as usize);
        ensure!(b.len() == 12 + n[2] + n[1] * 8 && n[0] <= 65536, BAD);
        let corners = meshopt::decode_vertex_buffer(&b[12..12 + n[2]], n[0])?;
        let (lo, hi) = b[12 + n[2]..].split_at(n[1] * 4);
        let mut last = [0u16; 4];
        let tris = (0..n[1])
            .map(|t| {
                let z: [u16; 4] = std::array::from_fn(|k| lo[t * 4 + k] as u16 | (hi[t * 4 + k] as u16) << 8);
                let d = z.map(|z| z >> 1 ^ (z & 1).wrapping_neg());
                let a = last[0].wrapping_add(d[0]);
                let b = a.wrapping_add(d[1]);
                last = [a, b, b.wrapping_add(d[2]), last[3].wrapping_add(d[3])];
                RayTri { v: [last[0], last[1], last[2]], material: last[3] }
            })
            .collect();
        Ok(Self { corners, tris, uv, min, max, holes })
    }
}
