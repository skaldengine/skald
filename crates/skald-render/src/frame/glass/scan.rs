//! Was Durchsichtiges in der Szene steht, wo es im Bild liegt und was davon Licht bündelt.
use super::super::{eye::Eye, figures::Skins};
use crate::{
    Instance, Lamp,
    gpu_types::InstanceGpu,
    res::{Resources, SOLID},
    view::I_GLASS,
};
use glam::{Vec2, Vec3, Vec4Swizzles};

/// Ein Körper, der Licht bündelt
#[derive(Clone, Copy, Debug)]
pub struct Caster {
    pub id: u32,
    pub mesh: u32,
    pub mid: Vec3,
    pub r: f32,
}
#[derive(Default)]
pub struct Seen {
    /// Alle durchsichtigen Dinge
    pub n: u32,
    /// Ausschnitt des Bildes, in dem welche liegen. None: keines im Blick
    pub lo: Option<[u32; 2]>,
    pub hi: Option<[u32; 2]>,
    /// Dasselbe genauer: 64 Zeilen mit 64 Bit über dem Bild, 1 = dort kann etwas stehen. Gegenstück: maybe() in
    /// shaders/glass_find.slang
    pub grid: Vec<u32>,
    /// Die nächsten zuerst
    pub casters: Vec<Caster>,
}

/// `copies`: Kugeln um Kopien aus Feldern. Licht bündeln sie nicht
pub fn scan(
    res: &Resources,
    things: &[Instance],
    table: &[InstanceGpu],
    skins: &Skins,
    eye: &Eye,
    copies: &[(Vec3, f32)],
) -> Seen {
    let mut s = Seen { n: copies.len() as u32, ..Default::default() };
    let mut part = Part { lo: Vec2::MAX, hi: Vec2::MIN, grid: vec![0; 2 * CELLS as usize] };
    copies.iter().for_each(|(mid, r)| part.add(eye, *mid, *r));
    for (k, (i, g)) in things.iter().zip(table).enumerate().filter(|(_, (_, g))| g.flags & I_GLASS != 0) {
        s.n += 1;
        let m = &res.meshes[i.mesh as usize];
        let b = Vec3::from_slice(&m.gpu.sphere[..3]);
        let (mid, r) = if i.skinned.is_some() {
            (Vec3::from_slice(&g.origin[..3]) + b * g.origin[3], m.gpu.sphere[3] * g.scale * 2.2)
        } else {
            (i.xform.transform_point3(b), m.gpu.sphere[3] * g.scale)
        };
        let far = mid.distance(eye.pos) - r;
        if g.flags >> 8 & SOLID != 0 && i.rt && r < 1.2 && far < 14.0 && i.skinned.is_none() {
            s.casters.push(Caster { id: k as u32, mesh: i.mesh, mid, r });
        }
        let hidden = i.skinned.is_some_and(|n| !skins.get(&n).is_some_and(|p| p.seen));
        if !hidden {
            part.add(eye, mid, r);
        }
    }
    let (lo, hi) = (part.lo.max(Vec2::ZERO), part.hi.min(eye.res));
    if hi.cmpgt(lo).all() {
        s.lo = Some([lo.x as u32, lo.y as u32]);
        s.hi = Some([hi.x.ceil() as u32, hi.y.ceil() as u32]);
    }
    s.grid = part.grid;
    s.casters.sort_by(|a, b| a.mid.distance_squared(eye.pos).total_cmp(&b.mid.distance_squared(eye.pos)));
    s
}

/// So viele Felder hat das Raster in beiden Richtungen
const CELLS: u32 = 64;

/// Ausschnitt des Bildes
struct Part {
    lo: Vec2,
    hi: Vec2,
    grid: Vec<u32>,
}
impl Part {
    fn add(&mut self, eye: &Eye, mid: Vec3, r: f32) {
        if !eye.sees(mid, r) {
            return;
        }
        let q = eye.vp * mid.extend(1.0);
        if q.w <= r * 1.05 + 0.1 {
            // Die Kamera steckt fast darin
            (self.lo, self.hi) = (Vec2::ZERO, eye.res);
            self.grid.fill(u32::MAX);
            return;
        }
        let px = (q.xy() / q.w * 0.5 + 0.5) * eye.res;
        let e = r / (q.w * q.w - r * r).sqrt() * eye.focal * (1.0 + px.distance(eye.res * 0.5) / eye.focal) + 3.0;
        self.lo = self.lo.min(px - e);
        self.hi = self.hi.max(px + e);
        // Am Rand eines weiten Blicks wird eine Kugel länglicher, als die Näherung sagt
        mark(&mut self.grid, px, e * 1.1, eye.res);
    }
}
/// Alle Felder ankreuzen, die ein Kreis um `mid` berührt, alles in Bildpunkten
fn mark(grid: &mut [u32], mid: Vec2, r: f32, res: Vec2) {
    let cell = res / CELLS as f32;
    let (lo, hi) = (((mid - r) / cell).max(Vec2::ZERO), (mid + r) / cell);
    if hi.cmplt(Vec2::ZERO).any() {
        return;
    }
    let to = |v: f32| (v as u32).min(CELLS - 1);
    for y in lo.y as u32..=to(hi.y) {
        for x in lo.x as u32..=to(hi.x) {
            let at = Vec2::new(x as f32, y as f32) * cell;
            if mid.clamp(at, at + cell).distance_squared(mid) <= r * r {
                grid[(y * 2 + x / 32) as usize] |= 1 << (x % 32);
            }
        }
    }
}

/// Die hellste Lampe an einem Ort: ihre Nummer
pub fn lamp(lights: &[Lamp], at: Vec3) -> Option<usize> {
    let power = |l: &Lamp| {
        let (way, open) = (at - l.pos, l.cone.map_or(-2.0, |c| c[1].to_radians().cos()));
        if way.length() > l.range || way.normalize_or_zero().dot(l.dir) < open {
            return 0.0;
        }
        l.color.element_sum() / (way.length_squared() + l.radius * l.radius).max(1e-4)
    };
    let best = (0..lights.len()).max_by(|a, b| power(&lights[*a]).total_cmp(&power(&lights[*b])))?;
    (power(&lights[best]) > 0.05).then_some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cells(grid: &[u32]) -> u32 {
        grid.iter().map(|w| w.count_ones()).sum()
    }
    #[test]
    fn a_circle_marks_only_what_it_touches() {
        let res = Vec2::new(1280.0, 640.0);
        let mut grid = vec![0; 128];
        // Mitten in einem Feld von 20 × 10 Punkten
        mark(&mut grid, Vec2::new(650.0, 325.0), 1.0, res);
        assert_eq!((cells(&grid), grid[32 * 2 + 1]), (1, 1));
        // Ein großer Kreis lässt die Ecken seines Quadrats frei
        mark(&mut grid, Vec2::new(640.0, 320.0), 200.0, res);
        let share = cells(&grid) as f32 / (20.0 * 40.0);
        assert!(share > 0.75 && share < 0.95, "{share}");
    }
    #[test]
    fn a_circle_beside_the_picture_marks_its_edge_or_nothing() {
        let res = Vec2::new(1280.0, 640.0);
        let mut grid = vec![0; 128];
        mark(&mut grid, Vec2::new(-50.0, 320.0), 20.0, res);
        mark(&mut grid, Vec2::new(1400.0, 320.0), 20.0, res);
        assert_eq!(cells(&grid), 0);
        mark(&mut grid, Vec2::new(1290.0, 320.0), 20.0, res);
        assert!(cells(&grid) > 0 && grid.iter().step_by(2).all(|w| *w == 0));
    }
}
