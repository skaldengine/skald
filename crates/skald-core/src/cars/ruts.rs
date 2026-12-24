//! Räder drücken Rillen in Schnee, Schlamm und Sand. Die bleiben, auch wenn die Kamera weiterfährt, siehe
//! `world/marks.rs`. Weit weg von ihr zählt niemand sie.
use super::{
    Garage,
    soil::{Names, for_cars, snow},
};
use crate::world::World;
use glam::{Vec2, Vec3Swizzles};
use skald_render::Stamp;

/// Weiter von jeder Kamera weg entstehen keine
const FAR: f32 = 80.0;
/// So viele kommen höchstens in einem Bild dazu
const MOST: usize = 32;
/// Nach so vielen Metern kommt der nächste Abdruck, nach mehr als `GAP` fängt eine neue Rille an
const STEP: f32 = 0.2;
const GAP: f32 = 3.0;

impl Garage {
    pub(super) fn press(&mut self, w: &mut World) {
        // Beim Nachrechnen eines Netzspiels sind die Rillen schon da
        if w.fx.muted {
            return;
        }
        let white = snow(w);
        let land = w.scape.as_ref().map(|s| s.country.clone());
        let land = land.filter(|c| c.land.desc.ground.iter().any(|g| g.soft > 0.002));
        if white[1] < 1.0 && land.is_none() {
            return;
        }
        let heard = w.book.surfaces.clone();
        let soil = self.surfaces.find(for_cars(&w.scene.sound.ground)).unwrap_or(0);
        let names = Names { all: &self.surfaces, heard: &heard, soil };
        let track = self.track.clone().filter(|t| !t.road.desc.on_land());
        let mut left = MOST;
        for v in self.cars.values_mut() {
            let at = v.car.s.pos.as_vec3();
            if at.distance(w.eye_near(at)) > FAR {
                continue;
            }
            for (i, o) in v.car.out.wheels.iter().enumerate().filter(|(_, o)| o.touching && o.who == 0) {
                let (p, old) = (o.at.xz(), v.ruts[i]);
                let way = p - old;
                let gone = way.length();
                if gone < STEP || left == 0 {
                    continue;
                }
                v.ruts[i] = p;
                // Am Anfang steht dort noch gar kein Ort
                if gone.is_nan() || gone > GAP {
                    continue;
                }
                let road = track.as_ref().is_some_and(|t| t.road.surface(o.at).is_some());
                let deep = if white[road as usize ^ 1] >= 1.0 {
                    if w.scene.weather.is_some() { (w.weather.snow_depth * 0.8).min(0.12) } else { 0.06 }
                } else if let Some(c) = land.as_ref().filter(|_| !road) {
                    self.beds.at(c, w.dug(), &names, p).soft * 0.6
                } else {
                    0.0
                };
                let deep = deep * (o.load / (v.make.desc.mass * 2.45)).clamp(0.4, 1.4);
                if deep < 0.002 {
                    continue;
                }
                let mid: Vec2 = (p + old) * 0.5;
                w.press(Stamp {
                    pos: mid.into(),
                    dir: (way / gone).into(),
                    len: gone * 0.5 + 0.2,
                    width: v.make.desc.axle(i).width * 0.55,
                    depth: deep,
                    pack: 0.95,
                });
                left -= 1;
            }
        }
    }
}
