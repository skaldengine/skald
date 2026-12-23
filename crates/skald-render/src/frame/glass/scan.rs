//! Was Durchsichtiges in der Szene steht, wo es im Bild liegt und was davon Licht bündelt.
use super::super::{eye::Eye, figures::Skins};
use crate::{
    Instance, LightGpu,
    gpu_types::InstanceGpu,
    res::{Resources, SOLID},
    view::I_GLASS,
};
use glam::{Vec3, Vec4Swizzles};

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
    /// Die nächsten zuerst
    pub casters: Vec<Caster>,
}

pub fn scan(res: &Resources, things: &[Instance], table: &[InstanceGpu], skins: &Skins, eye: &Eye) -> Seen {
    let mut s = Seen::default();
    let (mut lo, mut hi) = (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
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
        if hidden || !eye.sees(mid, r) {
            continue;
        }
        let q = eye.vp * mid.extend(1.0);
        if q.w <= r * 1.05 + 0.1 {
            // Die Kamera steckt fast darin
            (lo, hi) = (glam::Vec2::ZERO, eye.res);
            continue;
        }
        let px = (q.xy() / q.w * 0.5 + 0.5) * eye.res;
        let e = r / (q.w * q.w - r * r).sqrt() * eye.focal * (1.0 + px.distance(eye.res * 0.5) / eye.focal) + 3.0;
        lo = lo.min(px - e);
        hi = hi.max(px + e);
    }
    let (lo, hi) = (lo.max(glam::Vec2::ZERO), hi.min(eye.res));
    if hi.cmpgt(lo).all() {
        s.lo = Some([lo.x as u32, lo.y as u32]);
        s.hi = Some([hi.x.ceil() as u32, hi.y.ceil() as u32]);
    }
    s.casters.sort_by(|a, b| a.mid.distance_squared(eye.pos).total_cmp(&b.mid.distance_squared(eye.pos)));
    s
}

/// Die hellste Lampe an einem Ort: ihre Nummer
pub fn lamp(lights: &[LightGpu], at: Vec3) -> Option<usize> {
    let power = |l: &LightGpu| {
        let d2 = Vec3::from(l.pos).distance_squared(at);
        let on = if d2 < l.range * l.range { 1.0 } else { 0.0 };
        let turn = if l.cone > 0.0 && (at - Vec3::from(l.pos)).normalize_or_zero().dot(l.dir.into()) < l.cone { 0.0 } else { 1.0 };
        on * turn * Vec3::from(l.color).element_sum() / (d2 + l.radius * l.radius).max(1e-4)
    };
    let best = (0..lights.len()).max_by(|a, b| power(&lights[*a]).total_cmp(&power(&lights[*b])))?;
    (power(&lights[best]) > 0.05).then_some(best)
}
