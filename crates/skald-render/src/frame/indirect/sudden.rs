//! Springen Sonne oder Himmel um, etwa beim Vorspulen der Uhr, gilt das gemerkte Licht nicht mehr. Lampen melden das
//! selbst, siehe `LightGpu::since`.
use crate::Env;
use glam::Vec3;

/// So viel bleibt von Bild zu Bild: Das Lichtfeld kommt nur jedes achte ganz herum
const LASTING: f32 = 0.94;

#[derive(Default)]
pub struct Sudden {
    /// 0 = alles wie eben, 1 = nichts Gemerktes gilt noch
    pub now: f32,
    last: Option<Light>,
}
/// Was von außen kommt, beides als Beleuchtung
#[derive(Clone, Copy)]
struct Light {
    sun: Vec3,
    dir: Vec3,
    sky: Vec3,
}
impl Light {
    fn of(e: &Env) -> Self {
        let (a, h) = (e.sun_angle.to_radians(), e.sun_height.to_radians());
        Self {
            sun: Vec3::from(e.sun_color) * e.sun_strength,
            dir: Vec3::new(a.cos() * h.cos(), h.sin(), a.sin() * h.cos()),
            sky: (Vec3::from(e.zenith) * 0.55 + Vec3::from(e.horizon) * 0.45) * e.sky * std::f32::consts::PI,
        }
    }
    fn since(self, o: Self) -> f32 {
        let sun = self.sun.length().max(o.sun.length());
        let all = sun + self.sky.length().max(o.sky.length());
        let turned = self.dir.distance(o.dir) * 12.0 * sun;
        (((self.sun - o.sun).length() + (self.sky - o.sky).length()) * 1.5 + turned) / all.max(1e-6)
    }
}
impl Sudden {
    /// `fresh`: Es ist noch nichts gemerkt
    pub fn watch(&mut self, e: &Env, fresh: bool) {
        let new = Light::of(e);
        let jump = self.last.replace(new).map_or(0.0, |o| new.since(o));
        self.now = if fresh { 0.0 } else { jump.max(self.now * LASTING).min(1.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_jump_counts_and_a_passing_day_does_not() {
        let mut e = Env { sun_strength: 5.0, sun_height: 40.0, ..Default::default() };
        let mut s = Sudden::default();
        s.watch(&e, true);
        s.watch(&e, false);
        assert_eq!(s.now, 0.0);
        e.sun_height += 0.01;
        s.watch(&e, false);
        assert!(s.now < 0.01, "{}", s.now);
        e.sun_strength = 0.0;
        s.watch(&e, false);
        assert!(s.now > 0.3, "{}", s.now);
        (0..90).for_each(|_| s.watch(&e, false));
        assert!(s.now < 0.01);
    }
}
