//! Der Grund unter dem Meer, grob: Wo es flach wird, verlieren die Wellen ihre Höhe. Spiel und Karte lesen dasselbe
//! Raster von vier Metern, sonst schwämme ein Boot vor dem Strand auf einer anderen Welle als der gezeichneten.
use glam::Vec2;
use rayon::prelude::*;
use std::sync::Arc;

/// Stellen je Kante des Ausschnitts um die Kamera und ihr Abstand
const N: usize = 256;
const CELL: f32 = 4.0;
/// In solchen Schritten wandert er mit
const STEP: usize = 16;

/// Höhen um die Kamera, zeilenweise entlang z
#[derive(Clone, Debug)]
pub struct Shelf {
    pub corner: Vec2,
    pub list: Arc<Vec<f32>>,
}
impl Shelf {
    /// Ecke des Ausschnitts, wenn die Kamera bei `eye` steht
    pub fn corner(eye: Vec2) -> Vec2 {
        let step = STEP as f32 * CELL;
        ((eye - N as f32 * CELL * 0.5) / step).round() * step
    }
    /// Was der alte schon wusste, wird nicht noch einmal gefragt
    pub fn new(corner: Vec2, old: Option<&Self>, ground: impl Fn(Vec2) -> f32 + Sync) -> Self {
        let from = old.map(|o| (o, ((corner - o.corner) / CELL).round()));
        let known = |i: usize, j: usize| {
            let (o, by) = from?;
            let (x, z) = (i as f32 + by.x, j as f32 + by.y);
            let inside = x >= 0.0 && z >= 0.0 && x < N as f32 && z < N as f32;
            inside.then(|| o.list[z as usize * N + x as usize])
        };
        let mut list = vec![0.0; N * N];
        list.par_chunks_mut(N).enumerate().with_min_len(8).for_each(|(j, row)| {
            for (i, y) in row.iter_mut().enumerate() {
                let at = || ground(corner + Vec2::new(i as f32, j as f32) * CELL);
                *y = known(i, j).unwrap_or_else(at);
            }
        });
        Self { corner, list: Arc::new(list) }
    }
}
/// Grund unter `p`, aus denselben Stellen wie im Ausschnitt
pub fn ground(p: Vec2, at: impl Fn(Vec2) -> f32) -> f32 {
    let c = (p / CELL).floor();
    let f = p / CELL - c;
    let h = |x: f32, z: f32| at((c + Vec2::new(x, z)) * CELL);
    let (a, b) = (h(0.0, 0.0), h(0.0, 1.0));
    let (a, b) = (a + (h(1.0, 0.0) - a) * f.x, b + (h(1.0, 1.0) - b) * f.x);
    a + (b - a) * f.y
}
/// So viel ist von Wellen der Höhe `height` über der Tiefe `deep` übrig. Im Flachen sind sie höchstens gut halb so hoch
/// wie das Wasser tief. Gegenstück: `ocean_calm` in shaders/water_ocean.slang
#[inline]
pub fn calm(deep: f32, height: f32) -> f32 {
    let x = (0.6 * deep / height.max(0.01)).clamp(0.0, 1e3);
    x / (1.0 + x.powi(4)).sqrt().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_moved_part_equals_a_new_one() {
        let hill = |p: Vec2| (p.x * 0.01).sin() * 8.0 + p.y * 0.02;
        let a = Shelf::new(Shelf::corner(Vec2::ZERO), None, hill);
        let to = Shelf::corner(Vec2::new(150.0, -70.0));
        assert!(to != a.corner);
        assert_eq!(Shelf::new(to, Some(&a), hill).list, Shelf::new(to, None, hill).list);
        let far = Shelf::corner(Vec2::splat(9000.0));
        assert_eq!(Shelf::new(far, Some(&a), hill).list, Shelf::new(far, None, hill).list);
        // Zwischen den Stellen läuft eine Gerade
        let p = to + Vec2::new(4.0 * 20.5, 4.0 * 30.0);
        assert!((ground(p, hill) - hill(p)).abs() < 0.05);
    }
    #[test]
    fn waves_vanish_at_the_shore() {
        assert_eq!((calm(0.0, 3.0), calm(-2.0, 3.0)), (0.0, 0.0));
        assert!(calm(1.5, 3.0) < 0.31 && calm(12.0, 3.0) > 0.98 && calm(1e5, 0.0) > 0.99);
    }
}
