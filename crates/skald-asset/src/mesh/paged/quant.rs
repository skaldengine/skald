//! Ecken platzsparend: Orte auf einem Raster des ganzen Netzes, Normale und Tangente in 32 Bit, UV je Cluster.
//! Gleiche Orte ergeben in jedem Cluster dieselben Zahlen, deshalb bleiben Nahtstellen dicht.
//! Gegenstück: shaders/cluster.slang
use crate::mesh::{Vertex, oct_decode, oct_encode, unpack_normal};
use bytemuck::{Pod, Zeroable};
use glam::{IVec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Größte Zahl je Achse: 21 Bit
const TOP: f32 = 2_097_151.0;
/// Feiner als das braucht es kein Ding, das größer ist als ein Meter
const FINE: f32 = 1.0 / 16384.0;

/// Raster eines Netzes: Ort = (Zahl + `min`) · `step`
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub min: IVec3,
    pub step: f32,
}
/// Ecke, wie sie auf der Karte liegt
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct Corner {
    /// Dreimal 21 Bit, darüber die Händigkeit der Tangente
    pub pos: [u32; 2],
    /// Normale 2×11 Bit auf dem Oktaeder, darüber 9 Bit Drehung der Tangente und oben [`Corner::FIXED`]
    pub frame: u32,
    pub uv: [u16; 2],
    pub color: [u8; 4],
}

impl Grid {
    /// Raster über diesen Quader. Die Schritte sind Zweierpotenzen und zählen vom Ursprung: Aneinanderliegende Netze
    /// treffen sich dadurch genau
    pub fn new(min: Vec3, max: Vec3) -> Self {
        let size = (max - min).max_element().max(1e-6);
        let power = |x: f32| x.log2().ceil().exp2();
        let step = power(size / (TOP - 2.0)).max(FINE.min(power(size / 16384.0)));
        Self { min: (min / step).floor().as_ivec3(), step }
    }
    fn cell(&self, p: Vec3) -> [u32; 3] {
        // Was beim Vergröbern gewachsen ist, darf über den Rand ragen, aber nicht in die Nachbarzahl
        let q = (p / self.step).round().as_ivec3() - self.min;
        q.clamp(IVec3::ZERO, IVec3::splat(TOP as i32)).as_uvec3().to_array()
    }
    pub fn place(&self, q: [u32; 3]) -> Vec3 {
        (IVec3::from_array(q.map(|x| x as i32)) + self.min).as_vec3() * self.step
    }
}

/// Bereich der UV eines Clusters: Anfang und Schrittweite
pub fn uv_range(verts: impl Iterator<Item = [f32; 2]>) -> [f32; 4] {
    let (lo, hi) = verts.fold((Vec2::MAX, Vec2::MIN), |(l, h), v| (l.min(v.into()), h.max(v.into())));
    let s = (hi - lo).max(Vec2::ZERO) / 65535.0;
    [lo.x, lo.y, s.x, s.y]
}

/// Zwei feste Richtungen quer zu `n`, nach denen die Tangente gemessen wird (Duff u. a. 2017)
fn basis(n: Vec3) -> (Vec3, Vec3) {
    let s = if n.z >= 0.0 { 1.0 } else { -1.0 };
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    (Vec3::new(1.0 + s * n.x * n.x * a, s * b, -s * n.x), Vec3::new(b, s + n.y * n.y * a, -n.y))
}
fn frame_normal(f: u32) -> Vec3 {
    oct_decode(Vec2::new((f & 2047) as f32, (f >> 11 & 2047) as f32) / 2047.0 * 2.0 - 1.0)
}

impl Corner {
    /// Naht: Hier treffen verschiedene UV, Normalen oder Materialien aufeinander. Ein Relief hebt diese Ecke nicht an
    pub const FIXED: u32 = 1 << 31;

    pub fn pack(v: &Vertex, g: &Grid, uv: &[f32; 4]) -> Self {
        let q = g.cell(v.pos.into());
        let e = (oct_encode(unpack_normal(v.normal)) * 0.5 + 0.5) * 2047.0;
        let normal = e.x.round() as u32 | (e.y.round() as u32) << 11;
        let (t, b) = basis(frame_normal(normal));
        let tan = unpack_normal(v.tangent & !1);
        let turn = (tan.dot(b).atan2(tan.dot(t)) / TAU * 512.0).round() as i32 & 511;
        let fit = |x: f32, lo: f32, s: f32| if s > 0.0 { ((x - lo) / s).round().clamp(0.0, 65535.0) as u16 } else { 0 };
        Self {
            pos: [q[0] | q[1] << 21, q[1] >> 11 | q[2] << 10 | (v.tangent & 1) << 31],
            frame: normal | (turn as u32) << 22,
            uv: [fit(v.uv[0], uv[0], uv[2]), fit(v.uv[1], uv[1], uv[3])],
            color: v.color,
        }
    }
    pub fn cell(&self) -> [u32; 3] {
        let [a, b] = self.pos;
        [a & 0x1f_ffff, (a >> 21 | b << 11) & 0x1f_ffff, b >> 10 & 0x1f_ffff]
    }
    pub fn normal(&self) -> Vec3 {
        frame_normal(self.frame)
    }
    pub fn tangent(&self) -> Vec3 {
        let (t, b) = basis(self.normal());
        let (s, c) = ((self.frame >> 22 & 511) as f32 / 512.0 * TAU).sin_cos();
        t * c + b * s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{pack_normal, pack_tangent};

    #[test]
    fn corners_survive_packing() {
        let g = Grid::new(Vec3::new(-310.0, -4.0, 12.0), Vec3::new(420.0, 90.0, 700.0));
        assert!(g.step < 0.0006);
        let mut n = Vec3::new(0.3, -0.8, 0.52);
        for k in 0..500 {
            n = (n + Vec3::new((k as f32).sin(), (k as f32 * 1.7).cos(), (k as f32 * 0.3).sin())).normalize();
            let t = n.any_orthonormal_vector();
            let p = Vec3::new(k as f32 * 0.731 - 300.0, k as f32 * 0.11, 690.0 - k as f32 * 0.91);
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            let v = Vertex {
                pos: p.into(),
                normal: pack_normal(n),
                tangent: pack_tangent(t, sign),
                uv: [k as f32 * 0.01, 3.0],
                color: [k as u8, 2, 3, 4],
            };
            let c = Corner::pack(&v, &g, &[0.0, 3.0, 5.0 / 65535.0, 0.0]);
            assert!(g.place(c.cell()).distance(p) <= g.step);
            assert!(c.normal().dot(n) > 0.99999 && c.tangent().dot(t) > 0.9999, "{n} {t}");
            assert_eq!(c.pos[1] >> 31, (sign < 0.0) as u32);
            assert!((c.uv[0] as f32 * 5.0 / 65535.0 - v.uv[0]).abs() < 1e-4);
        }
    }
}
