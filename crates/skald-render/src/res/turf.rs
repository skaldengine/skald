//! Worauf Haare wachsen können: die Dreiecke des nahen Strahlennetzes einer Figur. Ihre Fläche braucht der Prozessor,
//! um zu wissen, wie viele Haare es werden, alles andere liest die Karte aus dem Netz.
use super::{GpuMesh, GroomDesc};
use glam::Vec3;
use skald_asset::{Figure, unpack_normal};

/// Ein Dreieck: Mitte, Fläche in m², Normale einer Ecke, je Farbkanal der größte Wert, Platz des Materials
struct Tri {
    mid: Vec3,
    area: f32,
    normal: u32,
    color: [u8; 4],
    slot: u32,
}
#[derive(Default)]
pub struct Turf(Vec<Tri>);
/// Der Teil mit einem Material, auf dem Haare stehen
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lot {
    /// Fläche bis einschließlich jedes Dreiecks. Kahle und fremde haben keine
    pub sums: Vec<f32>,
    pub area: f32,
    /// Kugel, die sich daran schmiegt: Mitte und Radius. Langes Haar fällt darüber, statt durch den Kopf
    pub ball: [f32; 4],
    /// 0 = rundum geschlossen wie ein Leib, 1 = alles zeigt in dieselbe Richtung
    pub open: f32,
}
impl Turf {
    /// `near`: So viele Dreiecke hat das nahe Netz
    pub(super) fn new(f: &Figure, near: usize) -> Self {
        let tri = |(t, slot): (&[u32], &u32)| {
            let v = [0, 1, 2].map(|k| &f.vertices[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            Tri {
                mid: (p[0] + p[1] + p[2]) / 3.0,
                area: 0.5 * (p[1] - p[0]).cross(p[2] - p[0]).length(),
                normal: v[0].normal,
                color: [0, 1, 2, 3].map(|c| v.iter().map(|v| v.color[c]).max().unwrap_or(0)),
                slot: *slot,
            }
        };
        Self(f.rt_indices.chunks_exact(3).zip(&f.rt_materials).take(near).map(tri).collect())
    }
    pub fn lot(&self, slot: u32, g: &GroomDesc) -> Lot {
        // Zehntausende kleine Zahlen: In einfacher Genauigkeit ginge die letzte Stelle verloren
        let mut sum = 0f64;
        let (mut sums, mut on, mut way) = (Vec::with_capacity(self.0.len()), vec![], Vec3::ZERO);
        for t in &self.0 {
            // Ein großes Dreieck reicht weiter als seine Mitte
            if t.slot == slot && g.grows(t.mid, t.color, t.area.sqrt()) {
                sum += t.area as f64;
                let n = unpack_normal(t.normal);
                way += n * t.area;
                on.push((t.mid, n));
            }
            sums.push(sum as f32);
        }
        let area = sum as f32;
        Lot { area, sums, ball: fit(&on), open: way.length() / area.max(1e-9) }
    }
}

impl GpuMesh {
    /// So viele verformte Ecken einer Figur brauchen die Haare darauf
    pub(crate) fn turf_need(&self) -> u32 {
        // Ohne ein fernes Netz steht das nahe an dessen Stelle
        self.rt_need[(self.info.rt_far == 0) as usize]
    }
}

/// Kugel, die sich am besten an eine Fläche schmiegt. Gesucht sind c und r mit p = c + r·n für alle Dreiecke, das geht
/// ohne Suche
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
    use crate::{Channel, SpotDesc};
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
        let (t, g) = (Turf::new(&figure(), 3), GroomDesc::default());
        let lot = t.lot(0, &g);
        assert_eq!((lot.sums, lot.area), (vec![0.5, 0.5, 1.0], 1.0));
        assert!((lot.open - 1.0).abs() < 1e-3);
        assert_eq!(t.lot(1, &g).area, 2.0);
        assert_eq!(t.lot(7, &g).area, 0.0);
        assert_eq!(Turf::default().lot(0, &g), Lot::default());
    }
    #[test]
    fn nothing_grows_where_mask_or_spots_forbid_it() {
        let mut f = figure();
        f.vertices[3].color[3] = 200;
        let t = Turf::new(&f, 3);
        let g = GroomDesc { mask: Channel::Alpha, ..Default::default() };
        assert_eq!(t.lot(0, &g).sums, [0.0, 0.0, 0.5]);
        let at = |x: f32, cut| SpotDesc { at: [x, 0.0, 0.0], size: 0.9, soft: 0.1, cut };
        let g = GroomDesc { spots: vec![at(9.0, false)], ..Default::default() };
        assert_eq!(t.lot(0, &g).area, 0.0);
        let g = GroomDesc { spots: vec![at(0.3, false)], ..Default::default() };
        assert!(t.lot(0, &g).area > 0.0);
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
