//! Lampen einer 2D-Szene: dieselben Beschreibungen wie in 3D, nur dass die dritte Zahl von `pos` die Höhe vor der Ebene
//! ist.
use super::{Plane, angle};
use crate::{
    scene::{Kind, LightDesc},
    world::{FLAT, SHINES, World},
};
use glam::{Quat, Vec2, Vec3};
use skald_render::{G_SHADOW, G_SUN, GlimGpu};

/// Ohne Angabe: so stark und so hoch vor der Ebene
const POWER: f32 = 1.5;
const HIGH: f32 = 1.0;

/// `at`: Mitte des Bildes, `half`: halbe sichtbare Fläche
pub(super) fn glims(w: &World, p: &Plane, at: Vec2, half: Vec2) -> Vec<GlimGpu> {
    let t = w.clock();
    let mut out = vec![];
    if let Some(s) = &p.desc.canvas.sun {
        let c = Vec3::from(s.color) * s.power;
        out.push(GlimGpu {
            pos: [at.x, at.y, s.front],
            range: 1e6,
            color: c.into(),
            radius: s.radius,
            dir: Vec2::from(s.dir).normalize_or(Vec2::NEG_Y).into(),
            cone: [-2.0; 2],
            flags: G_SUN | if s.shadow { G_SHADOW } else { 0 },
            air: s.fog,
        });
    }
    let mut put = |l: &LightDesc, pos: Vec3, rot: Quat, k: f32| {
        let g = glim(l, pos, rot, t, k, at);
        let off = Vec2::new(g.pos[0], g.pos[1]).abs() - half;
        if off.x < g.range && off.y < g.range {
            out.push(g);
        }
    };
    for l in w.scene.light.iter().filter(|l| l.power != Some(0.0)) {
        put(l, l.pos, Quat::IDENTITY, l.pos.x);
    }
    for e in w.entities.of(SHINES).filter(|e| e.is_drawn()) {
        if let Some(l) = e.light.as_ref().filter(|l| l.power != Some(0.0)) {
            put(l, e.pos.truncate().extend(0.0) + e.rot * l.pos * e.scale, e.rot, e.id as f32);
        }
    }
    for ((pos, c, power, range), ..) in w.fx.lights(&|_, _| f32::MIN) {
        let l = LightDesc { color: Some(c), power: Some(power), range, ..Default::default() };
        put(&l, pos, Quat::IDENTITY, 0.0);
    }
    out
}
/// `k`: eigene Zahl für ihr Flackern
fn glim(l: &LightDesc, pos: Vec3, rot: Quat, t: f32, k: f32, at: Vec2) -> GlimGpu {
    let mut gain = 1.0 + l.flicker * ((t * 11.0 + k).sin() * 0.6 + (t * 23.0 + k * 2.0).sin() * 0.4);
    let mut p = pos;
    if let Some(c) = &l.curve {
        gain *= c.at(t, k);
        p += c.sway(t, k);
    }
    // `light()` rechnet mit der Stärke für 3D, wenn keine dasteht
    let known = if l.power.is_none() && l.kind != Kind::Mesh { POWER / l.strength() } else { 1.0 };
    let dir = l.target.map_or(rot * l.dir, |t| t - pos).truncate().normalize_or(Vec2::NEG_Y);
    let cone = l.cone().map_or([-2.0; 2], |c| c.map(|d| d.to_radians().cos()));
    GlimGpu {
        pos: [p.x - at.x, p.y - at.y, if pos.z > 0.0 { p.z.max(0.05) } else { HIGH }],
        range: l.range,
        color: (l.light() * known * gain.max(0.0)).into(),
        radius: l.radius.max(0.0),
        dir: dir.into(),
        cone,
        flags: if l.shadow { G_SHADOW } else { 0 },
        air: l.fog,
    }
}

/// So weit außerhalb des Bildes wirft noch etwas seinen Schatten hinein, wie in shaders/flat_light.slang
const REACH: f32 = 14.0;

/// Kanten für die Schatten: Umrisse der Karten und Körper mit `shadow`
pub(super) fn walls(w: &World, p: &Plane, at: Vec2, half: Vec2) -> Vec<[f32; 4]> {
    let near = |a: Vec2, b: Vec2| {
        let (lo, hi) = (a.min(b) - at, a.max(b) - at);
        lo.x < half.x + REACH && hi.x > -half.x - REACH && lo.y < half.y + REACH && hi.y > -half.y - REACH
    };
    let mut out = vec![];
    let mut put = |a: Vec2, b: Vec2| {
        if near(a, b) {
            let (a, b) = (a - at, b - at);
            out.push([a.x, a.y, b.x, b.y]);
        }
    };
    p.stage.edges.iter().for_each(|e| put(e[0], e[1]));
    for e in w.entities.of(FLAT).filter(|e| e.is_drawn()) {
        let Some(b) = e.body2.as_ref().filter(|b| b.desc.shadow && b.on) else { continue };
        let (scale, a) = (e.scale.truncate(), angle(e.rot));
        let mid = e.pos.truncate() + Vec2::from_angle(a).rotate(b.desc.mid(scale));
        let o = b.desc.outline(scale, a);
        (0..o.len()).for_each(|i| put(mid + o[i], mid + o[(i + 1) % o.len()]));
    }
    out
}
/// Dreiecke der festen Flächen, die zu sehen sind
pub(super) fn mass(p: &Plane, at: Vec2, half: Vec2) -> Vec<[f32; 2]> {
    let seen = |t: &&[Vec2]| {
        let (lo, hi) = (t[0].min(t[1]).min(t[2]) - at, t[0].max(t[1]).max(t[2]) - at);
        lo.x < half.x + 2.0 && hi.x > -half.x - 2.0 && lo.y < half.y + 2.0 && hi.y > -half.y - 2.0
    };
    p.stage.mass.chunks_exact(3).filter(seen).flatten().map(|v| (*v - at).into()).collect()
}
