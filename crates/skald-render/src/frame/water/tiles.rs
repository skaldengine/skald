//! Kacheln für Seen und Meere, die sich bewegen: nahe der Kamera klein, zum Horizont hin immer größer. Alle haben
//! gleich viele Ecken. Gegenstück: shaders/water_sea.slang
use crate::Camera;
use glam::{Vec2, Vec3};

/// Kante der kleinsten Kachel in Metern
const LEAST: f32 = 2.0;
/// Näher als das Vielfache ihrer Kante wird eine Kachel geteilt. Muss zu `RANGE` im Shader passen
const RANGE: f32 = 2.4;
/// Vierecke je Kante
pub const QUADS: u32 = 16;
/// Mehr Kacheln zeichnet kein Gewässer. Bei 40 km Kante sind es ringsum knapp 1200
const MOST: usize = 1600;

/// Ecke x und z, Kante und Höhe der Kamera über dem Wasser. `lo`, `hi`: Rechteck des Gewässers
pub fn tiles(eye: Vec3, level: f32, lo: Vec2, hi: Vec2) -> Vec<[f32; 4]> {
    let size = (hi - lo).max_element().max(LEAST);
    let top = (size / LEAST).log2().ceil().exp2() * LEAST;
    let mut out = vec![];
    let h = eye.y - level;
    // Das Raster hängt an der Welt, nicht an der Kamera: Ecken wandern nicht
    let first = (lo / top).floor() * top;
    let last = (hi / top).ceil() * top;
    let (nx, nz) = (((last.x - first.x) / top) as usize, ((last.y - first.y) / top) as usize);
    for k in 0..nx * nz {
        let at = first + Vec2::new((k % nx) as f32, (k / nx) as f32) * top;
        split(at, top, Vec2::new(eye.x, eye.z), h, (lo, hi), &mut out);
    }
    out
}
fn split(at: Vec2, size: f32, eye: Vec2, h: f32, area: (Vec2, Vec2), out: &mut Vec<[f32; 4]>) {
    let end = at + size;
    if end.cmple(area.0).any() || at.cmpge(area.1).any() || out.len() >= MOST {
        return;
    }
    let near = (at - eye).max(eye - end).max(Vec2::ZERO);
    if size > LEAST && (near.length_squared() + h * h).sqrt() < size * RANGE {
        let half = size * 0.5;
        for (x, z) in [(0.0, 0.0), (half, 0.0), (0.0, half), (half, half)] {
            split(at + Vec2::new(x, z), half, eye, h, area, out);
        }
    } else {
        out.push([at.x, at.y, size, h]);
    }
}

/// Nur Kacheln behalten, die im Blickkegel liegen können. `wide`: Tangens des Winkels bis in die Bildecke.
/// `high`: Höhe der Wellen des offenen Meeres
pub fn seen(list: &mut Vec<[f32; 4]>, cam: &Camera, level: f32, wide: f32, high: f32) {
    let ahead = (cam.target - cam.pos).normalize_or(Vec3::NEG_Z);
    let cone = wide.atan();
    list.retain(|t| {
        let mid = Vec3::new(t[0] + t[2] * 0.5, level, t[1] + t[2] * 0.5) - cam.pos;
        // Halbe Diagonale und Platz für hohe Wellen
        let (far, r) = (mid.length(), t[2] * 0.75 + 8.0 + high);
        far <= r || mid.dot(ahead) / far >= (cone + (r / far).asin()).min(3.1).cos()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiles_cover_the_water_once_and_grow_with_distance() {
        let (lo, hi) = (Vec2::new(-2000.0, -1500.0), Vec2::new(2000.0, 1000.0));
        let t = tiles(Vec3::new(10.0, 3.0, 20.0), 0.0, lo, hi);
        assert!(t.len() > 40 && t.len() < 900, "{}", t.len());
        let area = |t: &[f32; 4]| {
            let (a, b) = (Vec2::new(t[0], t[1]).max(lo), (Vec2::new(t[0], t[1]) + t[2]).min(hi));
            ((b - a).x * (b - a).y) as f64
        };
        let sum: f64 = t.iter().map(area).sum();
        assert!((sum - 4000.0 * 2500.0).abs() < 10.0, "{sum}");
        // Nachbarn sind höchstens doppelt so groß, sonst klafften Risse
        for a in &t {
            for b in &t {
                let (pa, pb) = (Vec2::new(a[0], a[1]), Vec2::new(b[0], b[1]));
                let touch = pa.cmple(pb + b[2]).all() && pb.cmple(pa + a[2]).all();
                assert!(!touch || a[2] <= b[2] * 2.0);
            }
        }
        let cam = Camera { pos: Vec3::new(10.0, 3.0, 20.0), target: Vec3::new(10.0, 3.0, 0.0), ..Default::default() };
        let mut few = t.clone();
        seen(&mut few, &cam, 0.0, 1.2, 0.0);
        assert!(few.len() < t.len() / 2, "{}", few.len());
        // Was genau vor der Kamera liegt, bleibt
        assert!(few.iter().any(|t| t[0] <= 10.0 && t[0] + t[2] > 10.0 && t[1] <= -900.0 && t[1] + t[2] > -900.0));
    }
}
