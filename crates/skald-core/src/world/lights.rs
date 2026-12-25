//! Alle Lichter eines Bildes: Feuer mit ihrem Flackern, Lampen der Szene, der Dinge und der Effekte.
use super::World;
use super::things::SHINES;
use crate::scene::{FireDesc, Kind, LightDesc};
use glam::{Mat4, Quat, Vec3};
use skald_render::{FireView, Lamp};
use std::collections::HashMap;

/// Woran der Renderer eine Lampe wiedererkennt: Art und eigene Zahl
const SCENE: u64 = 1 << 60;
const FIRE: u64 = 2 << 60;
const THING: u64 = 3 << 60;
const EFFECT: u64 = 4 << 60;

impl World {
    /// `mesh`: Nummern der Netze, für Lampen aus leuchtenden Modellen
    pub(crate) fn lights(&self, mesh: &HashMap<String, u32>) -> (Vec<Lamp>, Vec<FireView>) {
        let (mut lights, mut fires) = (vec![], vec![]);
        for (f, k, id) in self.fires() {
            lights.push(glow(&f, self.clock() + k * 1.7, id));
            // Ohne Flamme wirft es nur Licht
            if f.heat() == 0.0 {
                continue;
            }
            fires.push(FireView {
                pos: f.pos,
                scale: f.scale,
                heat: f.heat(),
                stretch: [f.wide.max(0.01), f.tall.max(0.01)],
                taper: f.taper.clamp(0.0, 1.0),
                lean: f.lean,
                tint: f.tint,
                volume: f.volume,
            });
        }
        let t = self.clock();
        for l in self.places().flat_map(|s| &s.light).filter(|l| l.strength() > 0.0) {
            lights.push(lamp(l, l.pos, Quat::IDENTITY, t, l.pos.x, SCENE | place(l.pos)));
        }
        for ((pos, c, power, range), fog, id) in self.fx.lights(&|x, z| self.surface(x, z)) {
            let (id, color) = (EFFECT | id, Vec3::from(c) * power);
            lights.push(Lamp { id, pos, color, range, fog, ..Default::default() });
        }
        for e in self.entities.of(SHINES).filter(|e| e.is_drawn()) {
            let Some(l) = e.light.as_ref().filter(|l| l.strength() > 0.0) else { continue };
            let mut a = lamp(l, e.pos + e.rot * l.pos, e.rot, t, e.id as f32, THING | e.id as u64);
            if l.kind == Kind::Mesh {
                let Some(m) = mesh.get(&e.model) else { continue };
                a.mesh = Some((*m, e.xform()));
                a.color *= e.glow;
            }
            lights.push(a);
        }
        lights.extend(self.weather.flash_light());
        lights.extend(self.sim.iter().flat_map(|l| l.glare(self)));
        (lights, fires)
    }
    /// Brennende Feuer in der Welt, jedes mit einer Zahl, damit nicht alle im Takt flackern
    fn fires(&self) -> impl Iterator<Item = (FireDesc, f32, u64)> {
        let carried = self.entities.of(SHINES).filter(|e| e.is_drawn()).filter_map(|e| {
            let f = e.fire.clone()?;
            // Ohne eigene Flamme flackert es im Takt mit dem Feuer der Szene
            let k = if f.heat() > 0.0 { e.id as f32 } else { 0.0 };
            Some((FireDesc { pos: e.pos + e.rot * f.pos, ..f }, k, THING | 1 << 40 | e.id as u64))
        });
        let all = self
            .places()
            .filter_map(|s| s.fire.clone())
            .map(|f| (0.0, FIRE | place(f.pos), f))
            .map(|(k, id, f)| (f, k, id))
            .chain(carried);
        all.filter(|(f, ..)| f.power > 0.0 && f.scale > 0.0)
    }
}
/// Zahl aus dem Ort: Was fest steht, erkennt man daran wieder, auch wenn Zonen kommen und gehen
fn place(p: Vec3) -> u64 {
    let h = |h: u64, x: f32| (h ^ x.to_bits() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
    [p.x, p.y, p.z].into_iter().fold(7, h) >> 4
}

/// `rot`: Lage des Dings, an dem sie hängt. `k`: eigene Zahl für ihr Flackern
fn lamp(l: &LightDesc, pos: Vec3, rot: Quat, t: f32, k: f32, id: u64) -> Lamp {
    let mut gain = 1.0 + l.flicker * ((t * 11.0 + k).sin() * 0.6 + (t * 23.0 + k * 2.0).sin() * 0.4);
    let mut at = pos;
    if let Some(c) = &l.curve {
        gain *= c.at(t, k);
        at += c.sway(t, k);
    }
    let dir = l.target.map_or(rot * l.dir, |p| p - pos).normalize_or(Vec3::NEG_Y);
    Lamp {
        id,
        shape: l.shape(),
        pos: at,
        dir,
        side: side(dir, rot, l.roll),
        color: l.light() * gain.max(0.0),
        radius: l.radius.max(0.0),
        range: l.range,
        cone: l.cone(),
        size: l.size,
        picture: l.texture.clone(),
        channels: l.mask() as u16,
        both: l.two_sided,
        shadow: l.shadow,
        visible: l.seen(),
        gap: l.gap,
        fog: l.fog,
        mesh: None,
    }
}
/// Breite einer Fläche: waagerecht, solange sie nicht nach oben oder unten zeigt
fn side(dir: Vec3, rot: Quat, roll: f32) -> Vec3 {
    let up = rot * if (rot.inverse() * dir).y.abs() > 0.99 { Vec3::NEG_Z } else { Vec3::Y };
    Quat::from_axis_angle(dir, roll.to_radians()) * dir.cross(up).normalize_or(Vec3::X)
}

/// Licht eines Feuers zur Zeit `t`
fn glow(f: &FireDesc, t: f32, id: u64) -> Lamp {
    let fl = 0.86 + 0.09 * (t * 11.3).sin() * (t * 7.1).cos() + 0.05 * (t * 23.7 + (t * 3.1).sin() * 2.0).sin();
    let w = Vec3::new((t * 5.3).sin() * 0.03, (t * 6.7).sin() * 0.04, (t * 4.9).cos() * 0.03);
    // Neigt sie sich, geht ihr Licht mit
    let up = f.light_at * f.scale * f.tall / (1.0 + f.lean[0].powi(2) + f.lean[1].powi(2)).sqrt();
    Lamp {
        id,
        pos: f.pos + Vec3::new(f.lean[0], 1.0, f.lean[1]) * up + w,
        color: Vec3::from(f.light()) * f.power * fl,
        radius: 0.20 * f.scale * f.wide,
        range: f.range,
        fog: f.fog.max(0.0),
        channels: f.mask() as u16,
        ..Default::default()
    }
}

/// Ort und Lage einer Lampe an einem Ding, für `skald query` und den Editor
pub(super) fn aim(l: &LightDesc, x: &Mat4) -> (Vec3, Vec3) {
    let (_, rot, at) = x.to_scale_rotation_translation();
    let pos = at + rot * l.pos;
    (pos, l.target.map_or(rot * l.dir, |p| p - pos).normalize_or(Vec3::NEG_Y))
}
