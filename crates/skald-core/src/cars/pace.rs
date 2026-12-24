//! Wie schnell die Kurven gerade gehen: Können, Nässe, Schnee, Reifen und Schäden zusammen. Danach fahren die Fahrer des
//! Rechners, und danach färbt sich die Ideallinie für Menschen.
use super::{Vehicle, damp::Drier, soil};
use crate::world::World;
use skald_drive::{
    Surface, Surfaces,
    track::{Line, Pace, Road, Skill, pace},
};

/// Womit gerechnet wurde: Können, Nässe, Schnee, Zustand
pub(super) type Basis = [f32; 4];
/// Ändert sich etwas weniger, lohnt es nicht, neu zu rechnen
const MUCH: Basis = [0.01, 0.04, 0.2, 0.03];

pub(super) struct Going<'a> {
    dry: Option<&'a Drier>,
    wet: f32,
    white: f32,
    ground: &'a Surface,
}
impl<'a> Going<'a> {
    pub fn new(all: &'a Surfaces, r: &Road, dry: Option<&'a Drier>, w: &World) -> Self {
        let white = soil::snow(w)[0];
        let name = if white >= 1.0 { "snow" } else { r.desc.surface.as_str() };
        Self { dry, wet: w.weather.wet.clamp(0.0, 1.0), white, ground: all.get(all.find(name).unwrap_or(0)) }
    }
    pub fn basis(&self, v: &Vehicle, level: f32) -> Basis {
        let wet = self.wet * (1.0 - self.dry.map_or(0.0, |d| d.line));
        [level, wet, self.white, v.car.condition() * v.car.hurt.trust()]
    }
    pub fn stale(now: &Basis, then: &Basis) -> bool {
        (0..4).any(|i| (now[i] - then[i]).abs() > MUCH[i])
    }
    pub fn pace(&self, v: &Vehicle, line: &Line, b: &Basis) -> Pace {
        let (s, t) = (self.ground, &v.car.tyres);
        let thin = if self.white < 1.0 { 1.0 - 0.5 * self.white } else { 1.0 };
        let hold = s.grip * (1.0 + (t[0].desc.loose - 1.0) * s.loose) * thin * b[3];
        let damp = if self.dry.is_some() { 0.0 } else { self.wet };
        let mut skill = Skill::of(&v.make.desc, &t.each_ref().map(|t| t.desc.clone()), damp);
        skill.pull.iter_mut().for_each(|p| p[1] *= 1.0 - v.car.hurt.power);
        // Trocken gefahren ist nur die Linie, und auch die nicht überall gleich
        let rain = 1.0 - (t[0].desc.wet + t[1].desc.wet) * 0.5;
        let grip = |i: usize| match self.dry {
            Some(d) => hold * (1.0 - rain * self.wet * (1.0 - d.map.at(i as f32 * line.step, line.t[i]))),
            None => hold,
        };
        pace(line, &skill, b[0], &grip)
    }
}
