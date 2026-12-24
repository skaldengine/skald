//! Worauf Haare wachsen können: die Dreiecke des nahen Strahlennetzes einer Figur. Ihre Fläche braucht der Prozessor,
//! um zu wissen, wie viele Haare es werden, alles andere liest die Karte aus dem Netz.
use super::GpuMesh;
use glam::Vec3;
use skald_asset::{Figure, unpack_normal};

#[derive(Default)]
pub struct Turf {
    /// Je Dreieck seine Fläche in m² und der Platz seines Materials
    areas: Vec<f32>,
    slots: Vec<u16>,
}
/// Der Teil mit einem Material
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    /// Fläche bis einschließlich jedes Dreiecks. Fremde Dreiecke haben keine
    pub sums: Vec<f32>,
    pub area: f32,
}
impl Turf {
    /// `near`: So viele Dreiecke hat das nahe Netz
    pub(super) fn new(f: &Figure, near: usize) -> Self {
        let at = |i: u32| Vec3::from(f.vertices[i as usize].pos);
        let tris = f.rt_indices.chunks_exact(3).take(near);
        let area = |t: &[u32]| 0.5 * (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length();
        Self { areas: tris.map(area).collect(), slots: f.rt_materials.iter().take(near).map(|m| *m as u16).collect() }
    }
    pub fn lot(&self, slot: u32) -> Lot {
        // Zehntausende kleine Zahlen: In einfacher Genauigkeit ginge die letzte Stelle verloren
        let mut sum = 0f64;
        let one = |(a, s): (&f32, &u16)| {
            sum += if *s as u32 == slot { *a as f64 } else { 0.0 };
            sum as f32
        };
        let sums: Vec<f32> = self.areas.iter().zip(&self.slots).map(one).collect();
        Lot { area: sums.last().copied().unwrap_or(0.0), sums }
    }
}

impl GpuMesh {
    /// So viele verformte Ecken einer Figur brauchen die Haare darauf
    pub(crate) fn turf_need(&self) -> u32 {
        // Ohne ein fernes Netz steht das nahe an dessen Stelle
        self.rt_need[(self.info.rt_far == 0) as usize]
    }
}

/// Kugel, die sich am besten an eine Fläche schmiegt: Mitte und Radius. Langes Haar fällt darüber, statt durch den Kopf.
/// Gesucht sind c und r mit p = c + r·n für alle Ecken, das geht ohne Suche
pub(super) fn ball(f: &Figure, near: usize, slot: u32) -> [f32; 4] {
    let mine = f.rt_indices.chunks_exact(3).zip(&f.rt_materials).take(near).filter(|(_, m)| **m == slot);
    let all: Vec<(Vec3, Vec3)> = mine
        .flat_map(|(t, _)| t)
        .map(|i| &f.vertices[*i as usize])
        .map(|v| (Vec3::from(v.pos), unpack_normal(v.normal)))
        .collect();
    fit(&all)
}
fn fit(all: &[(Vec3, Vec3)]) -> [f32; 4] {
    if all.is_empty() {
        return [0.0; 4];
    }
    let n = all.len() as f32;
    let mid = all.iter().fold((Vec3::ZERO, Vec3::ZERO), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
    let (mut both, mut own) = (0.0, 0.0);
    for (p, d) in all {
        both += (*p - mid.0).dot(*d - mid.1);
        own += (*d - mid.1).length_squared();
    }
    let r = (both / own.max(1e-6)).max(0.0);
    let c = mid.0 - mid.1 * r;
    [c.x, c.y, c.z, r]
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::{Vertex, pack_normal};

    /// Zwei Dreiecke mit 0.5 m² und eines mit 2 m² aus anderem Material
    fn figure() -> Figure {
        let v = |x: f32, y: f32| Vertex { pos: [x, y, 0.0], normal: pack_normal(Vec3::Z), ..Default::default() };
        Figure {
            vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0), v(1.0, 1.0), v(2.0, 0.0), v(0.0, 2.0)],
            rt_indices: vec![0, 1, 2, 0, 4, 5, 1, 3, 2, 0, 1, 2],
            rt_materials: vec![0, 1, 0, 0],
            ..Default::default()
        }
    }
    #[test]
    fn only_the_near_mesh_and_the_right_material_count() {
        let t = Turf::new(&figure(), 3);
        assert_eq!(t.lot(0), Lot { sums: vec![0.5, 0.5, 1.0], area: 1.0 });
        assert_eq!(t.lot(1).area, 2.0);
        assert_eq!(t.lot(7).area, 0.0);
        assert_eq!(Turf::default().lot(0), Lot { sums: vec![], area: 0.0 });
    }
    #[test]
    fn a_scalp_finds_its_head() {
        let mid = Vec3::new(0.0, 1.7, 0.1);
        let half = (0..400).map(|i| {
            let (a, h) = (i as f32 * 2.4, 0.1 + 0.9 * i as f32 / 400.0);
            let n = Vec3::new(a.cos() * (1.0 - h * h).sqrt(), h, a.sin() * (1.0 - h * h).sqrt());
            (mid + n * 0.11, n)
        });
        let [x, y, z, r] = fit(&half.collect::<Vec<_>>());
        assert!((r - 0.11).abs() < 1e-3 && Vec3::new(x, y, z).distance(mid) < 1e-3, "{x} {y} {z} {r}");
        assert_eq!(fit(&[]), [0.0; 4]);
    }
}
