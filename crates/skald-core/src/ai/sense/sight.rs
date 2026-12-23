//! Sehen: Sichtfeld, Entfernung, Licht, Deckung nach Körperteilen. Jeder schaut zehnmal in der Sekunde, reihum.
use super::{SenseDesc, Senses, Track};
use crate::{
    phys::Sight,
    world::{CHAR, Char, Entity, Look, World},
};
use glam::Vec3;

/// Alle so vielen Bilder ist einer an der Reihe
const TURNS: u32 = 6;
/// Kopf, Brust, Hüfte, Füße: Höhe am Körper und wie sehr es auffällt
const PARTS: [(f32, f32); 4] = [(1.0, 0.3), (0.76, 0.35), (0.5, 0.2), (0.1, 0.15)];

/// Kopf einer Figur, auch geduckt und liegend
pub(super) fn head(e: &Entity) -> Vec3 {
    let c = e.char.as_ref();
    let bone = c.and_then(|c| c.anim.bone_pos("head")).filter(|p| p.distance(e.pos) < 4.0 * e.scale.y);
    bone.unwrap_or(e.pos + Vec3::Y * c.map_or(0.5, |c| c.desc.height * e.scale.y * 0.92))
}
/// Wohin jemand schaut. Der Kopf dreht sich höchstens 70 Grad aus der Laufrichtung.
fn gaze(w: &World, e: &Entity, c: &Char) -> Vec3 {
    let ahead = e.rot * Vec3::NEG_Z;
    let at = match c.look {
        Look::None => return ahead,
        Look::At(p) => p,
        Look::Entity(id) => match w.get(id) {
            Some(t) => t.pos,
            None => return ahead,
        },
    };
    let to = (at - e.pos).with_y(0.0).normalize_or(ahead);
    if to.dot(ahead) > 0.34 { to } else { (to + ahead * 1.5).normalize_or(ahead) }
}
impl Senses {
    pub(super) fn watch(&mut self, w: &World, frame: u32) {
        let dt = w.dt * TURNS as f32;
        let seers: Vec<u32> = self.list.keys().copied().filter(|id| (frame + id).is_multiple_of(TURNS)).collect();
        let marks: Vec<u32> = w.entities.of(CHAR).filter(|e| e.visible).map(|e| e.id).collect();
        for id in seers {
            let d = self.list[&id].clone();
            for of in marks.iter().filter(|m| **m != id) {
                if self.hostile(id, *of) {
                    self.see(w, &d, id, *of, dt);
                }
            }
        }
    }
    fn see(&mut self, w: &World, d: &SenseDesc, id: u32, of: u32, dt: f32) {
        let (Some(a), Some(b)) = (w.get(id), w.get(of)) else { return };
        let known = self.tracks.get(&(id, of)).map_or(0, |t| t.level) == 2;
        let (eye, top) = (head(a), head(b));
        let (to, far) = (top - eye, top.distance(eye));
        let reach = if known { d.range * 1.4 } else { d.range };
        let blind = |s: &mut Self| {
            if let Some(t) = s.tracks.get_mut(&(id, of)) {
                (t.seen, t.part) = (false, 0.0);
            }
        };
        if far > reach {
            return blind(self);
        }
        let look = gaze(w, a, a.char.as_ref().unwrap());
        let off = look.angle_between(to.with_y(0.0).normalize_or(look)).to_degrees();
        let half = d.fov * if known { 0.75 } else { 0.5 };
        // Aus dem Augenwinkel fällt nur auf, was nah ist oder sich bewegt
        let side = 0.35 * (1.0 - (off - half) / 35.0).clamp(0.0, 1.0);
        let mut cone = if off <= half { 1.0 } else { side };
        let speed = b.char.as_ref().map_or(0.0, |c| c.vel.length());
        if far < d.close && speed > 0.4 {
            cone = f32::max(cone, 0.7);
        }
        let hide = self.profile(of).visible;
        if cone <= 0.0 || hide <= 0.0 {
            return blind(self);
        }
        // Ein Fahrzeug verdeckt weder dem den Blick, der darin sitzt, noch ihn selbst
        let inside = [a, b].map(|e| e.char.as_ref().and_then(|c| c.mount).filter(|m| m.chair.is_some()).map(|m| m.on));
        let part = self.parts(w, eye, b.pos, top, inside);
        if part <= 0.0 {
            return blind(self);
        }
        let chest = b.pos.lerp(top, 0.75);
        let light = self.lamps.at(w, chest, Some(of));
        let fog = (-w.scene.env.fog * far * 0.6).exp();
        // Im Dunkeln wirkt alles weiter weg
        let clear = (0.22 + 0.78 * light) * fog;
        let near = 1.0 - far / (reach * clear).max(0.1);
        let new = Track {
            aware: 0.0,
            seen: false,
            at: b.pos,
            vel: Vec3::ZERO,
            time: w.time,
            light,
            part,
            how: "sight",
            level: 0,
        };
        if near <= 0.0 && far > d.close {
            return blind(self);
        }
        let motion = 0.65 + (speed / 4.0).min(0.9);
        let rate = 3.2 * near.max(0.25).powf(1.3) * cone * part.sqrt() * motion * hide * d.quick;
        let t = self.tracks.entry((id, of)).or_insert(new);
        t.aware = (t.aware + rate * dt).min(1.0);
        (t.seen, t.light, t.part, t.how) = (true, light, part, "sight");
        (t.at, t.time) = (b.pos, w.time);
        t.vel = b.char.as_ref().map_or(Vec3::ZERO, |c| c.vel);
    }
    /// Sichtbarer Anteil des Körpers
    fn parts(&mut self, w: &World, eye: Vec3, foot: Vec3, top: Vec3, inside: [Option<u32>; 2]) -> f32 {
        let mut sum = 0.0;
        for (h, weight) in PARTS {
            let p = foot.lerp(top, h);
            self.rays += 1;
            if past(w, eye, p, inside) {
                sum += weight;
            }
        }
        sum
    }
}
/// Durch so viele Scheiben hintereinander schaut noch jemand
const PANES: usize = 4;

/// Freie Sicht zwischen zwei Orten? Klares Glas stört nicht
pub fn clear(w: &World, a: Vec3, b: Vec3) -> bool {
    past(w, a, b, [None; 2])
}
/// Dasselbe an den Dingen `open` vorbei
fn past(w: &World, a: Vec3, b: Vec3, open: [Option<u32>; 2]) -> bool {
    let (d, mut at, mut s) = (b - a, a, Sight::default());
    for _ in 0..=PANES {
        let Some(h) = w.phys.look(at, d, at.distance(b) - 0.05, w.height.as_deref(), &s) else { return true };
        if !w.is_clear(h.entity) && !open.contains(&Some(h.entity)) {
            return false;
        }
        (at, s.ignore) = (h.pos, h.entity);
    }
    false
}
/// Liegt nichts dazwischen, auch kein Glas? Für alles, was man hört
pub(super) fn open(w: &World, a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    w.phys.ray(a, d, d.length() - 0.05, w.height.as_deref()).is_none()
}
