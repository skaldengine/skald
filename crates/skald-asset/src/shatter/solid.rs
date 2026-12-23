//! Netz zum Schneiden: Ecken tragen ihre Lage im verzerrten und im echten Raum.
use super::clay::Warp;
use crate::{RawMesh, Vertex, pack_normal, unpack_normal};
use glam::{DVec2, DVec3, Vec2, Vec3};

#[derive(Clone, Copy)]
pub(super) struct Corner {
    /// Verzerrt, hier wird geschnitten
    pub p: DVec3,
    pub o: DVec3,
    pub n: Vec3,
    pub uv: Vec2,
    pub c: [f32; 4],
}
impl Corner {
    pub fn of(v: &Vertex) -> Self {
        let o = Vec3::from(v.pos).as_dvec3();
        Self { p: o, o, n: unpack_normal(v.normal), uv: v.uv.into(), c: v.color.map(f32::from) }
    }
    pub fn mix(a: &Self, b: &Self, t: f64) -> Self {
        let f = t as f32;
        Self {
            p: a.p.lerp(b.p, t),
            o: a.o.lerp(b.o, t),
            n: a.n.lerp(b.n, f).normalize_or(a.n),
            uv: a.uv.lerp(b.uv, f),
            c: std::array::from_fn(|k| a.c[k] + (b.c[k] - a.c[k]) * f),
        }
    }
    /// Feste Reihenfolge zweier Ecken, damit beide Dreiecke an einer Kante denselben Punkt ausrechnen
    pub fn before(&self, b: &Self) -> bool {
        (self.o.x, self.o.y, self.o.z) < (b.o.x, b.o.y, b.o.z)
    }
}
#[derive(Clone, Copy)]
pub(super) struct Tri {
    pub v: [Corner; 3],
    pub mat: u32,
    /// −1 = alte Oberfläche, sonst Nummer der Nachbarzelle hinter dieser Bruchfläche
    pub face: i32,
}
impl Tri {
    pub fn area(&self) -> f64 {
        (self.v[1].o - self.v[0].o).cross(self.v[2].o - self.v[0].o).length() * 0.5
    }
    pub fn mid(&self) -> DVec3 {
        (self.v[0].o + self.v[1].o + self.v[2].o) / 3.0
    }
}
pub(super) type Solid = Vec<Tri>;

pub(super) fn from_mesh(m: &RawMesh, of: impl Iterator<Item = usize>) -> Solid {
    let corner = |i: u32| Corner::of(&m.vertices[i as usize]);
    of.map(|t| Tri { v: [0, 1, 2].map(|k| corner(m.indices[t * 3 + k])), mat: m.tri_material[t], face: -1 }).collect()
}

/// Kanten halbieren, bis keine länger ist. Entscheidet nur nach der Kante, deshalb bleibt das Netz dicht.
pub(super) fn refine(mut s: Solid, longest: f64) -> Solid {
    for _ in 0..12 {
        let mut out = Vec::with_capacity(s.len() * 2);
        let mut any = false;
        for t in &s {
            let v = &t.v;
            let cut = [0, 1, 2].map(|k| v[k].o.distance(v[(k + 1) % 3].o) > longest);
            let mid = |k: usize| {
                let (a, b) = (&v[k], &v[(k + 1) % 3]);
                if a.before(b) { Corner::mix(a, b, 0.5) } else { Corner::mix(b, a, 0.5) }
            };
            let mut put = |a, b, c| out.push(Tri { v: [a, b, c], ..*t });
            let n = cut.iter().filter(|c| **c).count();
            any |= n > 0;
            // So drehen, dass die Fälle gleich aussehen: erste Kante geteilt, bei zweien die letzte ganz
            let r = match n {
                1 => cut.iter().position(|c| *c).unwrap(),
                2 => (cut.iter().position(|c| !*c).unwrap() + 1) % 3,
                _ => 0,
            };
            let (a, b, c) = (v[r], v[(r + 1) % 3], v[(r + 2) % 3]);
            match n {
                0 => put(a, b, c),
                1 => {
                    let m = mid(r);
                    put(a, m, c);
                    put(m, b, c);
                }
                2 => {
                    let (m, k) = (mid(r), mid((r + 1) % 3));
                    put(m, b, k);
                    put(a, m, k);
                    put(a, k, c);
                }
                _ => {
                    let (x, y, z) = (mid(0), mid(1), mid(2));
                    put(a, x, z);
                    put(x, b, y);
                    put(z, y, c);
                    put(x, y, z);
                }
            }
        }
        s = out;
        if !any || s.len() > 900_000 {
            break;
        }
    }
    s
}

pub(super) fn warp(s: &mut Solid, w: &Warp) {
    s.iter_mut().flat_map(|t| &mut t.v).for_each(|c| c.p = w.there(c.o));
}

/// Ebene Koordinaten auf einer Schnittfläche
pub(super) fn flat(n: DVec3) -> (DVec3, DVec3) {
    let x = n.any_orthonormal_vector();
    (x, n.cross(x))
}

/// Zurück zum Rohnetz: gleiche Ecken zusammenlegen, Normalen der Bruchflächen neu bestimmen.
pub(super) fn to_mesh(s: &Solid, materials: &[String], inside: u32) -> RawMesh {
    let mut m = RawMesh { materials: vec![], ..Default::default() };
    let mut used = vec![u32::MAX; materials.len()];
    let mut seen = std::collections::HashMap::new();
    let mut soft: Vec<(usize, Vec3)> = vec![];
    for t in s {
        let e = (t.v[1].o - t.v[0].o).cross(t.v[2].o - t.v[0].o).as_vec3();
        if e.length_squared() < 1e-24 {
            continue;
        }
        let mat = if t.face < 0 { t.mat } else { inside } as usize;
        if used[mat] == u32::MAX {
            used[mat] = m.materials.len() as u32;
            m.materials.push(materials[mat].clone());
        }
        let mut ids = [0u32; 3];
        for (k, c) in t.v.iter().enumerate() {
            let q = (c.o * 2e4).round();
            // Innen teilen sich alle Dreiecke einer Bruchfläche die Ecken, außen nur gleiche Normalen und UV
            let kind = if t.face < 0 {
                (pack_normal(c.n), (c.uv.x * 4096.0) as i32, (c.uv.y * 4096.0) as i32, -1)
            } else {
                (0, 0, 0, t.face)
            };
            let key = (q.x as i64, q.y as i64, q.z as i64, kind, mat);
            ids[k] = *seen.entry(key).or_insert_with(|| {
                let color = c.c.map(|x| x.clamp(0.0, 255.0) as u8);
                let pos = c.o.as_vec3().into();
                m.vertices.push(Vertex { pos, normal: pack_normal(c.n), tangent: 0, uv: c.uv.into(), color });
                if t.face >= 0 {
                    soft.push((m.vertices.len() - 1, Vec3::ZERO));
                }
                m.vertices.len() as u32 - 1
            });
            if t.face >= 0
                && let Ok(i) = soft.binary_search_by_key(&(ids[k] as usize), |s| s.0)
            {
                soft[i].1 += e;
            }
        }
        if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
            m.indices.extend(ids);
            m.tri_material.push(used[mat]);
        }
    }
    for (i, n) in soft {
        m.vertices[i].normal = pack_normal(n.normalize_or(Vec3::Y));
    }
    m
}

/// Umlaufzahl eines Punktes um gerichtete Strecken: über einem halben Umlauf liegt er im Festen
pub(super) fn winding(p: DVec2, seg: &[(DVec2, DVec2)]) -> f64 {
    let turn = |(a, b): &(DVec2, DVec2)| {
        let (a, b) = (*a - p, *b - p);
        a.perp_dot(b).atan2(a.dot(b))
    };
    seg.iter().map(turn).sum::<f64>() / std::f64::consts::TAU
}
