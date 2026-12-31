use super::{
    blade::{Blade, color},
    print::print,
    sheet::{Sheet, trimmed},
};
use crate::mesh::{Vertex, unpack_normal};
use glam::{Vec2, Vec3};

const BENT: f32 = 0.35;
const END: f32 = 0.6;

pub(super) fn card(part: &[u32], verts: &[Vertex]) -> Option<Blade> {
    let s = Sheet::of(part, verts)?;
    let shown = print(&s.pieces, s.half)?;
    let (mid, trim) = trimmed(&s.pieces, s.half);
    let more = s.area / (s.half * trim).element_product() / 4.0;
    let half = s.half * trim * s.lift * (more / s.lift.element_product()).sqrt();
    let c = s.mid + s.long * (mid.x * s.half.x) + s.wide * (mid.y * s.half.y);
    let end = |side: f32| {
        let far = |c: &&(u32, Vec2)| c.1.x * side >= END;
        let last = s.corners.iter().max_by(|a, b| (a.1.x * side).total_cmp(&(b.1.x * side))).map_or(part[0], |c| c.0);
        let (mut sum, mut n) = ([0.0; 4], 0.0);
        for (i, _) in s.corners.iter().filter(far) {
            sum.iter_mut().zip(color(verts, *i)).for_each(|(s, c)| *s += c);
            n += 1.0;
        }
        (last, if n > 0.0 { sum.map(|s| s / n) } else { color(verts, last) })
    };
    let (root, tip) = (end(-1.0), end(1.0));
    let normal: Vec3 = part.iter().map(|i| unpack_normal(verts[*i as usize].normal)).sum();
    let bent = s.depth * (s.depth / (half.y * 2.0)).clamp(BENT, 1.0);
    Some(Blade {
        root: c - s.long * half.x,
        tip: c + s.long * half.x,
        side: s.wide,
        width: half.y * 2.0,
        err: bent.max((half - s.half).length()).max(shown.off * s.half.length() * 1.2),
        normal: normal.normalize_or(Vec3::Y),
        ends: [root.0, tip.0],
        color: [root.1, tip.1],
        uv: None,
        card: Some(shown.uv),
        slim: half.y / half.x,
    })
}
