//! Wie groß ein Netz seine Texturen zeigt: je Material die Fläche, die es in der Welt und in UV einnimmt, und wo.
use glam::{Vec2, Vec3};
use skald_asset::Mesh;

/// Eine Stelle des Netzes: Quader und welche Materialien darin vorkommen
#[derive(Clone, Debug)]
pub struct Spot {
    pub min: Vec3,
    pub max: Vec3,
    /// Platz in der Materialliste des Netzes
    pub material: u16,
}
/// Grundlage für die Frage, welche Texturstufen aus einer Entfernung zu sehen sind
#[derive(Clone, Debug, Default)]
pub struct Reach {
    /// Meter je Einheit UV, für jedes Material
    pub uv: Vec<f32>,
    pub spots: Vec<Spot>,
}
/// Große Netze werden in Würfel zerlegt, so viele entlang der längsten Seite
const CELLS: f32 = 12.0;
/// Kleinere Würfel lohnen nicht
const CELL: f32 = 3.0;

impl Reach {
    pub fn new(m: &Mesh) -> Self {
        let n = m.info.materials.len();
        let (mut area, mut flat) = (vec![0.0f32; n], vec![0.0f32; n]);
        let size = m.info.max - m.info.min;
        let cell = (size.max_element() / CELLS).max(CELL);
        let mut spots = std::collections::BTreeMap::<([i32; 3], u16), Spot>::new();
        let many = if m.info.rt_far > 0 { m.info.rt_far as usize } else { m.rt_materials.len() };
        for (t, &k) in m.rt_indices.chunks_exact(3).zip(&m.rt_materials).take(many) {
            let v = [0, 1, 2].map(|i| &m.vertices[t[i] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            let u = v.map(|v| Vec2::from(v.uv));
            area[k as usize] += (p[1] - p[0]).cross(p[2] - p[0]).length();
            flat[k as usize] += (u[1] - u[0]).perp_dot(u[2] - u[0]).abs();
            let (min, max) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            let at = (((min + max) * 0.5 - m.info.min) / cell).floor().as_ivec3().to_array();
            let s = spots.entry((at, k as u16)).or_insert(Spot { min, max, material: k as u16 });
            (s.min, s.max) = (s.min.min(min), s.max.max(max));
        }
        let uv = area.iter().zip(&flat).map(|(a, f)| if *f > 1e-9 { (a / f).sqrt() } else { 0.0 }).collect();
        Self { uv, spots: spots.into_values().collect() }
    }
}
