//! Welcher Block liegt auf dieser Linie? Von Zelle zu Zelle, keine wird übersprungen.
use crate::{
    cell::{Cell, block},
    desc::ShapeDesc,
    stand::Stand,
};
use glam::{IVec3, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Struck {
    pub at: IVec3,
    pub cell: Cell,
    /// Die Zelle davor: Dorthin käme ein neuer Block
    pub before: IVec3,
    pub normal: Vec3,
    pub dist: f32,
}
/// `dir` hat die Länge 1. `stops`: welche Blöcke zählen
pub fn ray(s: &Stand, from: Vec3, dir: Vec3, far: f32, stops: impl Fn(&crate::Kind) -> bool) -> Option<Struck> {
    if dir.length_squared() < 1e-8 || !from.is_finite() || !dir.is_finite() {
        return None;
    }
    let near = s.near();
    // Wer auf einer Achse gar nicht läuft, bleibt in seiner Zelle, auch wenn er genau auf ihrer unteren Kante beginnt
    let step = IVec3::from(dir.to_array().map(|d| if d < 0.0 { -1 } else { 1 }));
    // Weg bis zur nächsten Wand je Achse und von einer zur nächsten
    let each = dir.abs().max(Vec3::splat(1e-9)).recip();
    let mut at = block(from);
    let edge = at.as_vec3() + step.max(IVec3::ZERO).as_vec3();
    let mut next = ((edge - from) * step.as_vec3()).max(Vec3::ZERO) * each;
    let (mut t, mut normal, mut before) = (0.0, Vec3::ZERO, at);
    while t <= far {
        let cell = near.get(at);
        if !cell.is_air() {
            let k = s.maker.stock.kind(cell);
            if stops(k)
                && let Some((d, n)) = enter(k.shape, from - at.as_vec3(), dir, t, normal)
                && d <= far
            {
                return Some(Struck { at, cell, before, normal: n, dist: d });
            }
        }
        // Über und unter der Welt kommt nichts mehr
        if dir.y >= 0.0 && at.y >= s.maker.desc.height || dir.y <= 0.0 && at.y < 0 {
            return None;
        }
        let axis = if next.x < next.y && next.x < next.z {
            0
        } else if next.y < next.z {
            1
        } else {
            2
        };
        t = next[axis];
        next[axis] += each[axis];
        before = at;
        at[axis] += step[axis];
        normal = Vec3::ZERO;
        normal[axis] = -step[axis] as f32;
    }
    None
}
/// Wo der Strahl die Gestalt in der Zelle trifft. `p`: sein Anfang von ihrer Ecke aus, `t`: wo er in die Zelle tritt
fn enter(shape: ShapeDesc, p: Vec3, dir: Vec3, t: f32, normal: Vec3) -> Option<(f32, Vec3)> {
    let (lo, hi) = match shape {
        ShapeDesc::Cube | ShapeDesc::Liquid => return Some((t, normal)),
        ShapeDesc::Slab => (Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0)),
        // Etwas größer als das Bild davon, sonst trifft man es kaum
        ShapeDesc::Cross => (Vec3::new(0.15, 0.0, 0.15), Vec3::new(0.85, 0.8, 0.85)),
        ShapeDesc::Post => (Vec3::new(0.35, 0.0, 0.35), Vec3::new(0.65, 0.7, 0.65)),
    };
    let inv = Vec3::from(dir.to_array().map(|d| if d.abs() < 1e-9 { 1e9_f32.copysign(d) } else { 1.0 / d }));
    let (a, b) = ((lo - p) * inv, (hi - p) * inv);
    let (from, to) = (a.min(b), a.max(b));
    let (near, far) = (from.max_element(), to.min_element());
    if near > far || far < 0.0 {
        return None;
    }
    let axis = if near == from.x {
        0
    } else if near == from.y {
        1
    } else {
        2
    };
    let mut n = Vec3::ZERO;
    n[axis] = -dir[axis].signum();
    Some((near.max(0.0), n))
}
