//! Liegt ein Gewässer im Blick? Sonst braucht das Bild weder Wellen noch Oberfläche.
use super::super::eye::Eye;
use crate::{WaterDesc, water::COLS};
use glam::Vec3;

/// So viele Reihen eines Flusses teilen sich einen Kasten. Der ganze Fluss in einem wäre fast immer im Blick
const ROWS: usize = 12;

/// Kästen um ein Gewässer: Mitte und halbe Kanten
pub struct Sight(Vec<[Vec3; 2]>);
impl Sight {
    /// `band`: Ecken eines Flusses, reihenweise. Leer bei einem See
    pub fn new(d: &WaterDesc, band: &[Vec3]) -> Self {
        // Platz für Wellen, Stau vor Steinen und alles, was in der Karte noch rundet
        let more = Vec3::splat(1.0 + d.waves.max(0.0));
        if band.is_empty() {
            return Self(vec![[d.pos, Vec3::new(d.size[0], 0.0, d.size[1]) * 0.5 + more]]);
        }
        let last = band.len() / COLS;
        // Die letzte Reihe eines Kastens ist die erste des nächsten: Dazwischen klafft nichts
        let parts = (0..last.saturating_sub(1).max(1)).step_by(ROWS);
        Self(
            parts
                .map(|r| {
                    let rows = &band[r * COLS..((r + ROWS + 1) * COLS).min(band.len())];
                    let (lo, hi) = rows.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
                    [(lo + hi) * 0.5, (hi - lo) * 0.5 + more]
                })
                .collect(),
        )
    }
    pub fn seen(&self, eye: &Eye) -> bool {
        self.0.iter().any(|b| inside(&eye.frustum, b))
    }
}
/// Liegt ein Kasten wenigstens zum Teil vor allen Ebenen?
fn inside(planes: &[[f32; 4]], [mid, half]: &[Vec3; 2]) -> bool {
    planes.iter().all(|p| {
        let n = Vec3::new(p[0], p[1], p[2]);
        n.dot(*mid) + n.abs().dot(*half) + p[3] >= 0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Nur was vor der Ebene x = 0 liegt, ist zu sehen
    const RIGHT: [[f32; 4]; 1] = [[1.0, 0.0, 0.0, 0.0]];
    #[test]
    fn a_river_is_seen_where_a_piece_of_it_is() {
        // Ein Fluss von x = -100 bis 100, zwei Meter breit
        let row = |x: f32| (0..COLS).map(move |c| Vec3::new(x, 0.0, c as f32 * 2.0 / (COLS - 1) as f32));
        let band: Vec<Vec3> = (0..101).flat_map(|r| row(r as f32 * 2.0 - 100.0)).collect();
        let s = Sight::new(&WaterDesc::default(), &band);
        let seen = s.0.iter().filter(|b| inside(&RIGHT, b)).count();
        assert_eq!(s.0.len(), 9);
        assert!((4..=6).contains(&seen), "{seen}");
        // Keine Reihe fehlt
        for x in [-100.0, -52.0, 0.0, 99.0] {
            assert!(s.0.iter().any(|[m, h]| (x - m.x).abs() <= h.x), "{x}");
        }
    }
    #[test]
    fn a_lake_behind_the_camera_is_not_seen() {
        let lake = |x| WaterDesc { pos: Vec3::new(x, 0.0, 0.0), size: [10.0, 10.0], ..Default::default() };
        let seen = |x| Sight::new(&lake(x), &[]).0.iter().any(|b| inside(&RIGHT, b));
        assert!(seen(20.0) && seen(-5.5) && !seen(-20.0));
    }
}
