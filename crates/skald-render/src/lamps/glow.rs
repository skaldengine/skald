//! Leuchtende Teile eines Netzes als kleine, gleich helle Stücke. So wird aus einem Modell eine Lampe.
use anyhow::Result;
use glam::Vec3;
use skald_asset::Model;

/// Stücke je Netz. Genug für weiche Schatten
const N: usize = 128;
/// So viele Proben der Fläche fasst ein Stück zusammen
const K: usize = 16;

/// Eine Probe der Fläche: Ort und Normale
type Spot = (Vec3, Vec3);

/// Ein Stück der leuchtenden Fläche, im Raum des Modells
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub pos: Vec3,
    pub normal: Vec3,
    /// Halbmesser der Scheibe, die für das Stück steht. Gebogenes bleibt ein Punkt: Seine Scheibe stünde ab
    pub wide: f32,
}

#[derive(Clone, Debug)]
pub struct Glow {
    pub patches: Vec<Piece>,
    /// Leuchtende Fläche in m²
    pub area: f32,
    /// Je Material des Netzes: Anteil an der Fläche, mit der Maske seines Leuchtens
    parts: Vec<f32>,
    pub center: Vec3,
    pub radius: f32,
}
impl Glow {
    /// `shine`: Leuchten und Maske eines Materials, `None` = dunkel
    pub fn new(m: &Model, shine: impl Fn(&str) -> Option<([f32; 3], f32)>) -> Result<Option<Self>> {
        let mats: Vec<_> = m.info.materials.iter().map(|n| shine(n).filter(|s| s.0 != [0.0; 3])).collect();
        if mats.iter().all(Option::is_none) {
            return Ok(None);
        }
        // Je leuchtendem Dreieck: Ecken, Leuchten und wie viel davon bis hierher zusammenkam
        let (mut tris, mut sum, mut area, mut parts) = (vec![], 0.0f32, 0.0, vec![0.0; mats.len()]);
        for t in m.faces()?.0 {
            let (p, id) = (t.pos, t.material as usize);
            let Some((c, mask)) = mats.get(id).copied().flatten() else { continue };
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let a = n.length() * 0.5;
            // Wie in trace.slang: Maske < 0 kommt aus dem Blau der Eckenfarben
            let k =
                if mask < 0.0 { t.color.iter().map(|c| (c[2] as f32 / 255.0).powi(2)).sum::<f32>() / 3.0 } else { 1.0 };
            let w = a * k * Vec3::from(c).max_element();
            if w <= 0.0 {
                continue;
            }
            sum += w;
            area += a;
            parts[id] += a * k;
            tris.push((p, n.normalize_or(Vec3::Y), sum));
        }
        if tris.is_empty() {
            return Ok(None);
        }
        let mut spots: Vec<Spot> = (0..N * K)
            .map(|k| {
                let at = (k as f32 + 0.5) / (N * K) as f32 * sum;
                let t = &tris[tris.partition_point(|t| t.2 < at).min(tris.len() - 1)];
                // Gleichmäßig im Dreieck verteilt (R2-Folge)
                let (mut u, mut v) = ((k as f32 * 0.754_877_7).fract(), (k as f32 * 0.569_840_3).fract());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                (t.0[0] + (t.0[1] - t.0[0]) * u + (t.0[2] - t.0[0]) * v, t.1)
            })
            .collect();
        let mut patches = Vec::with_capacity(N);
        let (low, high) = bounds(&spots, |s| s.0);
        split(&mut spots, low.distance(high) * 0.25, &mut patches);
        let center = patches.iter().map(|p| p.pos).sum::<Vec3>() / N as f32;
        let radius = patches.iter().map(|p| p.pos.distance(center) + p.wide).fold(0.0, f32::max);
        parts.iter_mut().for_each(|p| *p /= area);
        Ok(Some(Self { patches, area, parts, center, radius }))
    }
    /// Mittlere Leuchtdichte. `of`: Leuchten des so vielten Materials im Netz, wie es jetzt ist
    pub fn shine(&self, of: impl Fn(usize) -> Option<[f32; 3]>) -> [f32; 3] {
        let all = self.parts.iter().enumerate().filter(|p| *p.1 > 0.0);
        all.filter_map(|(k, p)| Some(Vec3::from(of(k)?) * *p)).sum::<Vec3>().into()
    }
}

fn bounds(s: &[Spot], of: impl Fn(&Spot) -> Vec3) -> (Vec3, Vec3) {
    s.iter().map(of).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)))
}
/// Halbiert die Proben, wo sie am weitesten auseinander liegen, bis je Stück `K` bleiben. So liegen die Stücke
/// gleichmäßig, egal in welcher Reihenfolge die Dreiecke kommen. `turn`: So viele Meter zählt eine andere Richtung
fn split(s: &mut [Spot], turn: f32, out: &mut Vec<Piece>) {
    if s.len() <= K {
        return out.push(piece(s));
    }
    let (a, b) = bounds(s, |s| s.0);
    let (c, d) = bounds(s, |s| s.1 * turn);
    let (e, f) = (b - a, d - c);
    let by_place = e.max_element() >= f.max_element();
    let axis = (if by_place { e } else { f }).max_position();
    let key = |s: &Spot| if by_place { s.0[axis] } else { s.1[axis] };
    let half = s.len() / 2;
    s.select_nth_unstable_by(half, |a, b| key(a).total_cmp(&key(b)));
    let (a, b) = s.split_at_mut(half);
    split(a, turn, out);
    split(b, turn, out);
}
fn piece(s: &[Spot]) -> Piece {
    let n = s.len() as f32;
    let mid = s.iter().map(|s| s.0).sum::<Vec3>() / n;
    let normal = s.iter().map(|s| s.1).sum::<Vec3>().normalize_or(s[0].1);
    // Eine Scheibe mit derselben Streuung um die Mitte
    let wide = (2.0 * s.iter().map(|s| s.0.distance_squared(mid)).sum::<f32>() / n).sqrt();
    let flat = s.iter().all(|s| s.1.dot(normal) > 0.995 && (s.0 - mid).dot(normal).abs() < wide * 0.05);
    if flat {
        return Piece { pos: mid, normal, wide };
    }
    let near = s.iter().min_by(|a, b| a.0.distance_squared(mid).total_cmp(&b.0.distance_squared(mid)));
    let (pos, normal) = *near.unwrap_or(&s[0]);
    Piece { pos, normal, wide: 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cut(mut spots: Vec<Spot>) -> Vec<Piece> {
        let (mut out, (a, b)) = (vec![], bounds(&spots, |s| s.0));
        split(&mut spots, a.distance(b) * 0.25, &mut out);
        out
    }
    fn even(k: usize) -> (f32, f32) {
        ((k as f32 * 0.754_877_7).fract(), (k as f32 * 0.569_840_3).fract())
    }
    /// Ein Quadrat von 2 m: Überall liegt gleich viel Fläche, auch wenn die Proben in anderer Reihenfolge kommen
    #[test]
    fn a_flat_face_is_covered_evenly() {
        let all: Vec<Spot> =
            (0..N * K).map(even).map(|(u, v)| (Vec3::new(u * 2.0, 0.0, v * 2.0), Vec3::NEG_Y)).collect();
        let back: Vec<Spot> = all.iter().rev().copied().collect();
        for p in [cut(all), cut(back)] {
            assert_eq!(p.len(), N);
            assert!(p.iter().all(|p| p.normal == Vec3::NEG_Y && p.wide > 0.05 && p.wide < 0.2));
            let left = p.iter().filter(|p| p.pos.x < 1.0).count();
            assert!((60..=68).contains(&left), "{left} of {N} on the left");
        }
    }
    /// Was sich biegt, bleibt ein Punkt auf der Fläche, und beide Seiten einer Platte bekommen gleich viel
    #[test]
    fn curves_stay_points_and_both_sides_count() {
        let ball = |(u, v): (f32, f32)| {
            let (y, a) = (u * 2.0 - 1.0, v * std::f32::consts::TAU);
            let r = (1.0 - y * y).sqrt();
            Vec3::new(r * a.cos(), y, r * a.sin())
        };
        let p = cut((0..N * K).map(even).map(ball).map(|p| (p, p)).collect());
        assert!(p.iter().all(|p| p.wide == 0.0 && (p.pos.length() - 1.0).abs() < 1e-3));
        let plate = |k: usize| {
            let ((u, v), up) = (even(k), if k % 2 == 0 { 1.0 } else { -1.0 });
            (Vec3::new(u, up * 0.01, v), Vec3::Y * up)
        };
        let p = cut((0..N * K).map(plate).collect());
        let up = p.iter().filter(|p| p.normal.y > 0.0).count();
        assert!((60..=68).contains(&up), "{up} of {N} on top");
    }
}
