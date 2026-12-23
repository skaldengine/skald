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
    let mut part = Part { lo: Vec2::MAX, hi: Vec2::MIN };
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
    s.casters.sort_by(|a, b| a.mid.distance_squared(eye.pos).total_cmp(&b.mid.distance_squared(eye.pos)));
    s
}

/// Ausschnitt des Bildes
struct Part {
    lo: Vec2,
    hi: Vec2,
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
            return;
        }
        let px = (q.xy() / q.w * 0.5 + 0.5) * eye.res;
        let e = r / (q.w * q.w - r * r).sqrt() * eye.focal * (1.0 + px.distance(eye.res * 0.5) / eye.focal) + 3.0;
        self.lo = self.lo.min(px - e);
        self.hi = self.hi.max(px + e);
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
