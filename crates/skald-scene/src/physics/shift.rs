//! Gelenke, Seile, Stoffe und Räume mit einem Teil der Welt an ihren Platz bringen: große Welten und Prefabs.
use crate::{Origin, SceneDesc};
use glam::{Quat, Vec3};
use std::sync::Arc;

/// Wohin ein Prefab seine Dinge stellt
pub(crate) struct Move<'a> {
    pub point: &'a dyn Fn(Vec3) -> Vec3,
    pub turn: &'a dyn Fn([f32; 3]) -> [f32; 3],
    /// Name eines Dings darin, wie er in der Welt heißt
    pub name: &'a dyn Fn(&str) -> String,
    /// Wer den Prefab hingestellt hat
    pub by: Option<&'a Arc<Origin>>,
    pub inside: &'a dyn Fn(&str) -> bool,
    pub root: &'a str,
    pub scale: f32,
}

impl SceneDesc {
    /// Was in der Welt festgemacht ist, an einen anderen Ort
    pub fn shift_yard(&mut self, by: Vec3) {
        self.volume.iter_mut().for_each(|v| v.pos += by);
        self.cloth.iter_mut().for_each(|c| c.pos += by);
        for r in &mut self.rope {
            r.from += if r.a.is_empty() { by } else { Vec3::ZERO };
            r.to += if r.b.is_empty() { by } else { Vec3::ZERO };
        }
        for j in self.joint.iter_mut().filter(|j| j.b.is_empty()) {
            j.to.iter_mut().for_each(|t| *t += by);
        }
    }
    /// Alles aus einem Prefab anhängen
    pub(crate) fn put_yard(&mut self, p: &SceneDesc, m: &Move) {
        // Punkte an einem Ding zählen in dessen Achsen, freie Punkte in der Welt
        let end = |of: &str, at: Vec3| if of.is_empty() { (m.point)(at) } else { at * m.scale };
        // `name/knochen` behält den Knochen
        let inner = |n: &str| (m.inside)(n) || n.rsplit_once('/').is_some_and(|(n, _)| (m.inside)(n));
        let name = |n: &str| if inner(n) { (m.name)(n) } else { n.to_string() };
        let from = |o: &Option<Arc<Origin>>| match (o, m.by) {
            (Some(o), Some(by)) => Some(Arc::new(o.inside(by))),
            _ => o.clone(),
        };
        for j in &p.joint {
            let mut j = j.clone();
            j.to = j.to.map(|t| end(&j.b, t));
            j.at *= m.scale;
            j.length = j.length.map(|l| l * m.scale);
            (j.name, j.a, j.b) = ((m.name)(&j.name), name(&j.a), name(&j.b));
            self.joint.push(j);
        }
        for r in &p.rope {
            let mut r = r.clone();
            r.origin = from(&r.origin);
            (r.from, r.to) = (end(&r.a, r.from), end(&r.b, r.to));
            (r.name, r.a, r.b) = ((m.name)(&r.name), name(&r.a), name(&r.b));
            [&mut r.link, &mut r.radius, &mut r.pair, &mut r.scale].into_iter().for_each(|x| *x *= m.scale);
            r.plank = r.plank.map(|b| b * m.scale);
            self.rope.push(r);
        }
        for c in &p.cloth {
            let mut c = c.clone();
            c.origin = from(&c.origin);
            (c.name, c.pos, c.rot) = ((m.name)(&c.name), (m.point)(c.pos), (m.turn)(c.rot));
            c.scale *= m.scale;
            c.pin.iter_mut().for_each(|p| {
                p.to = name(&p.to);
                p.radius *= m.scale;
            });
            self.cloth.push(c);
        }
        // Wind und Schwerkraft zählen in den Achsen der Welt: Sie drehen sich mit, aber unten bleibt unten
        let level = Quat::from_rotation_y((m.turn)([0.0; 3])[0].to_radians());
        for v in &p.volume {
            let mut v = v.clone();
            (v.wind, v.gravity) = (level * v.wind, v.gravity.map(|g| level * g));
            (v.name, v.pos, v.rot) = ((m.name)(&v.name), (m.point)(v.pos), (m.turn)(v.rot));
            v.size.iter_mut().for_each(|s| *s *= m.scale);
            self.volume.push(v);
        }
        for v in &p.vehicle {
            let mut v = v.clone();
            v.origin = from(&v.origin);
            (v.name, v.body) = ((m.name)(&v.name), name(&v.body));
            if v.body.is_empty() {
                (v.name, v.body) = (m.root.into(), m.root.into());
            }
            for w in &mut v.wheel {
                w.at *= m.scale;
                w.radius *= m.scale;
                w.on = name(&w.on);
            }
            v.travel *= m.scale;
            self.vehicle.push(v);
        }
    }
}
