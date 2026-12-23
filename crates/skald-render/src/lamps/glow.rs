//! Leuchtende Teile eines Netzes als kleine, gleich helle Stücke. So wird aus einem Modell eine Lampe.
use glam::Vec3;
use skald_asset::Mesh;

/// Stücke je Netz. Genug für weiche Schatten
const N: usize = 128;

#[derive(Clone, Debug)]
pub struct Glow {
    /// Ort und Normale im Modell
    pub patches: Vec<(Vec3, Vec3)>,
    /// Leuchtende Fläche in m²
    pub area: f32,
    /// Je Material des Netzes: Anteil an der Fläche, mit der Maske seines Leuchtens
    parts: Vec<f32>,
    pub center: Vec3,
    pub radius: f32,
}
impl Glow {
    /// `shine`: Leuchten und Maske eines Materials, `None` = dunkel
    pub fn new(m: &Mesh, shine: impl Fn(&str) -> Option<([f32; 3], f32)>) -> Option<Self> {
        let mats: Vec<_> = m.info.materials.iter().map(|n| shine(n).filter(|s| s.0 != [0.0; 3])).collect();
        if mats.iter().all(Option::is_none) {
            return None;
        }
        // Je leuchtendem Dreieck: Ecken, Leuchten und wie viel davon bis hierher zusammenkam
        let (mut tris, mut sum, mut area, mut parts) = (vec![], 0.0f32, 0.0, vec![0.0; mats.len()]);
        for (t, id) in m.rt_indices.chunks_exact(3).zip(&m.rt_materials).take(tris_of(m)) {
            let Some((c, mask)) = mats.get(*id as usize).copied().flatten() else { continue };
            let v = [0, 1, 2].map(|i| &m.vertices[t[i] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            let a = n.length() * 0.5;
            // Wie in trace.slang: Maske < 0 kommt aus dem Blau der Eckenfarben
            let k =
                if mask < 0.0 { v.iter().map(|v| (v.color[2] as f32 / 255.0).powi(2)).sum::<f32>() / 3.0 } else { 1.0 };
            let w = a * k * Vec3::from(c).max_element();
            if w <= 0.0 {
                continue;
            }
            sum += w;
            area += a;
            parts[*id as usize] += a * k;
            tris.push((p, n.normalize_or(Vec3::Y), sum));
        }
        if tris.is_empty() {
            return None;
        }
        let patches: Vec<_> = (0..N)
            .map(|k| {
                let at = (k as f32 + 0.5) / N as f32 * sum;
                let t = &tris[tris.partition_point(|t| t.2 < at).min(tris.len() - 1)];
                // Gleichmäßig im Dreieck verteilt (R2-Folge)
                let (mut u, mut v) = ((k as f32 * 0.754_877_7).fract(), (k as f32 * 0.569_840_3).fract());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                (t.0[0] + (t.0[1] - t.0[0]) * u + (t.0[2] - t.0[0]) * v, t.1)
            })
            .collect();
        let center = patches.iter().map(|p| p.0).sum::<Vec3>() / N as f32;
        let radius = patches.iter().map(|p| p.0.distance(center)).fold(0.0, f32::max);
        parts.iter_mut().for_each(|p| *p /= area);
        Some(Self { patches, area, parts, center, radius })
    }
    /// Mittlere Leuchtdichte. `of`: Leuchten des so vielten Materials im Netz, wie es jetzt ist
    pub fn shine(&self, of: impl Fn(usize) -> Option<[f32; 3]>) -> [f32; 3] {
        let all = self.parts.iter().enumerate().filter(|p| *p.1 > 0.0);
        all.filter_map(|(k, p)| Some(Vec3::from(of(k)?) * *p)).sum::<Vec3>().into()
    }
}
/// Nur das feine Strahlennetz, dahinter kann das für die Ferne liegen
fn tris_of(m: &Mesh) -> usize {
    if m.info.rt_far > 0 { m.info.rt_far as usize } else { usize::MAX }
}
