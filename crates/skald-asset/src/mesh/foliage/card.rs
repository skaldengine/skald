//! Blätter und Halme mit Textur: ein Viereck um den ganzen Teil, die UV folgen der Fläche als lineare Abbildung.
use super::blade::{Blade, color};
use crate::mesh::Vertex;
use glam::{Mat3, Vec2, Vec3};

/// Lage eines Teils im Raum
pub(super) struct Frame {
    /// Das eine Ende
    pub start: Vec3,
    pub axis: Vec3,
    pub len: f32,
    /// Weitester Abstand zur Achse
    pub wide: Vec3,
}

/// Lineare Abbildung von (längs, quer) auf die Textur
struct UvMap {
    u: Vec3,
    v: Vec3,
}
impl UvMap {
    fn at(&self, s: f32, q: f32) -> Vec2 {
        Vec2::new(self.u.dot(Vec3::new(1.0, s, q)), self.v.dot(Vec3::new(1.0, s, q)))
    }
}

/// `ends`: Ecken an Wurzel und Spitze. Liefert nichts, wenn ein Viereck den Teil schlecht wiedergibt.
pub(super) fn card(part: &[u32], verts: &[Vertex], f: &Frame, ends: [u32; 2], normal: Vec3) -> Option<Blade> {
    let side = f.wide.try_normalize()?;
    let pos = |i: u32| Vec3::from(verts[i as usize].pos);
    let uv = |i: u32| Vec2::from(verts[i as usize].uv);
    let used: f32 = part.chunks_exact(3).map(|t| (uv(t[1]) - uv(t[0])).perp_dot(uv(t[2]) - uv(t[0])).abs()).sum();
    if used < 1e-7 {
        return None;
    }
    let (mut lo, mut hi, mut flat) = (Vec2::MAX, Vec2::MIN, 0.0f32);
    let up = f.axis.cross(side);
    let place = |d: Vec3| Vec2::new(d.dot(f.axis) / f.len, d.dot(side) / f.len);
    // Kleinste Quadrate: uv = c + s * längs + q * quer
    let (mut m, mut r) = (Mat3::ZERO, [Vec3::ZERO; 2]);
    for i in part {
        let d = pos(*i) - f.start;
        let c = place(d);
        (lo, hi, flat) = (lo.min(c), hi.max(c), flat.max(d.dot(up).abs()));
        let k = Vec3::new(1.0, c.x, c.y);
        m += Mat3::from_cols(k * k.x, k * k.y, k * k.z);
        let t = uv(*i);
        (r[0], r[1]) = (r[0] + k * t.x, r[1] + k * t.y);
    }
    if m.determinant().abs() < 1e-9 || hi.y - lo.y < 1e-4 {
        return None;
    }
    let map = UvMap { u: m.inverse() * r[0], v: m.inverse() * r[1] };
    // Gebogene Halme liegen gerade in der Textur. Ein Viereck darum zeigte fremde Stücke, sie bleiben ein schmales
    // Dreieck
    let diag = map.at(lo.x, lo.y).distance(map.at(hi.x, hi.y)).max(1e-6);
    let off = part
        .iter()
        .map(|i| {
            let c = place(pos(*i) - f.start);
            map.at(c.x, c.y).distance(uv(*i)) / diag
        })
        .fold(0.0, f32::max);
    let cross = map.at(0.0, lo.y).distance(map.at(0.0, hi.y)) / diag;
    if off > 0.10 || off > cross * 0.2 {
        return None;
    }
    // `start` ist das eine Ende. Die Wurzel kann auch das andere sein, dann nur die Farben tauschen
    let base = f.start + side * (lo.y + hi.y) * 0.5 * f.len;
    let near = pos(ends[0]).distance_squared(f.start) < pos(ends[1]).distance_squared(f.start);
    let ends = if near { ends } else { [ends[1], ends[0]] };
    Some(Blade {
        root: base + f.axis * lo.x * f.len,
        tip: base + f.axis * hi.x * f.len,
        side,
        width: (hi.y - lo.y) * f.len,
        err: (flat * 0.35).max(off * f.len * 0.6),
        normal,
        ends,
        color: ends.map(|i| color(verts, i)),
        uv: Some(map.at(0.5, 0.0)),
        card: Some([map.at(lo.x, lo.y), map.at(lo.x, hi.y), map.at(hi.x, hi.y), map.at(hi.x, lo.y)]),
    })
}
