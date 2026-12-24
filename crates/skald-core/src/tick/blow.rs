//! Figuren brechen, was zerbrechlich ist: mit Klinge, Faust oder Schwanz, und mit ihrem Gewicht, wenn sie dagegen
//! rennen. Nur wer `[smash]` in seiner Datei hat, kann das.
use crate::{
    phys::Hit,
    world::{CHAR, Smash, World},
};
use glam::Vec3;
use serde::Deserialize;

/// `[smash]` in `characters/<name>.toml`, bei Größe 1
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SmashDesc {
    /// Stoß eines Angriffs, Ns
    pub blow: f32,
    /// Dieser Anteil ihres Schwungs geht in das, wogegen sie rennt
    pub run: f32,
}
/// Langsamer stößt niemand etwas ein, schneller hat ein Skript sie versetzt, m/s
const RUNS: (f32, f32) = (1.0, 40.0);
/// So viele Bilder sieht sie voraus: Was nachgibt, soll sie nicht erst aufhalten
const AHEAD: f32 = 1.5;
/// Wo am Leib sie anstößt, Anteile ihrer Höhe
const HEIGHTS: [f32; 3] = [0.3, 0.55, 0.8];
/// Welche Stellen einer Klinge treffen, von ihrem Anfang an
const EDGE: [f32; 3] = [1.0, 0.6, 0.2];

impl World {
    fn is_brittle(&self, id: u32) -> bool {
        self.wrecks.list.contains_key(&id) || self.breakable(id).is_some()
    }
    /// Die Klinge der Figur an Stelle `i` ging eben von `last` nach `now`. Jedes Ding trifft ein Angriff einmal
    pub(super) fn blow(&mut self, i: usize, last: (Vec3, Vec3), now: (Vec3, Vec3)) {
        let e = &self.entities[i];
        let Some(c) = e.char.as_ref().filter(|c| c.desc.smash.blow > 0.0 && !self.wrecks.kinds.is_empty()) else {
            return;
        };
        let Some(a) = &c.attack else { return };
        let able = |id: u32| !a.done.contains(&id) && self.is_brittle(id);
        let mut way = EDGE.iter().map(|u| (last.0.lerp(last.1, *u), now.0.lerp(now.1, *u)));
        let Some(h) = way.find_map(|(p, q)| self.phys.strike(p, q - p, a.radius.abs().max(0.01), able)) else {
            return;
        };
        let dir = (now.1 - last.1).normalize_or((h.pos - e.pos).normalize_or(Vec3::NEG_Y));
        let impulse = dir * c.desc.smash.blow * e.scale.x.powi(3);
        self.entities[i].char.as_mut().and_then(|c| c.attack.as_mut()).unwrap().done.push(h.entity);
        self.smash(h.entity, &Smash { at: h.pos, impulse, radius: 0.0, speed: 0.0, felt: None });
    }
    /// Wer in etwas Zerbrechliches rennt, stößt es mit seinem Schwung an. Steht er erst davor, hat er keinen mehr
    pub(super) fn ram(&mut self) {
        if self.wrecks.kinds.is_empty() {
            return;
        }
        let dt = self.dt.max(1e-3);
        let mut rams: Vec<(u32, Smash)> = vec![];
        for e in self.entities.of(CHAR) {
            let Some(c) = e.char.as_ref().filter(|c| c.desc.smash.run > 0.0 && c.mount.is_none() && e.stands()) else {
                continue;
            };
            let v = ((e.pos - e.prev.w_axis.truncate()) / dt).with_y(0.0);
            if !(RUNS.0..RUNS.1).contains(&v.length()) {
                continue;
            }
            let (s, d) = (e.scale.x, &c.desc);
            let (r, momentum) = (d.radius * s, d.weight * s.powi(3) * d.smash.run);
            // Eine Stufe, die sie hinaufsteigt, stößt sie nicht um
            let spot = |h: &f32| e.pos + Vec3::Y * (d.height * h).max(d.step + d.radius) * s;
            let able = |id: u32| id != e.id && self.is_brittle(id);
            let hit = |h: &f32| self.phys.strike(spot(h), v * dt * AHEAD, r, able);
            let Some(Hit { entity, pos: at, normal, .. }) = HEIGHTS.iter().find_map(hit) else { continue };
            // Wer an einer Wand entlangläuft, stößt nicht dagegen
            let into = v.dot(normal).abs();
            if into >= RUNS.0 {
                let impulse = v.normalize() * into * momentum;
                rams.push((entity, Smash { at, impulse, radius: 0.0, speed: 0.0, felt: None }));
            }
        }
        for (id, s) in rams {
            self.smash(id, &s);
        }
    }
}
