//! Nach dem Regen fährt sich die Ideallinie trocken. Gerechnet wird nur, solange die Straße nass ist und jemand darauf
//! fährt. Im Netzspiel gibt es das nicht: Jeder Rechner sähe andere Reifen rollen und rechnete andere Haftung.
use super::Garage;
use crate::world::World;
use skald_drive::track::{Damp, Line};
use skald_render::Drying;
use std::sync::Arc;

/// Nasser muss es sein, damit sich etwas trocken fahren lässt
const WET: f32 = 0.03;
/// So oft wandert die Karte ins Bild, s
const OFTEN: f32 = 0.25;
/// Starker Regen macht die Linie in so vielen Sekunden wieder nass
const SOON: f32 = 22.0;

pub struct Drier {
    pub map: Damp,
    pub seen: Option<Arc<Drying>>,
    /// So trocken ist die Ideallinie im Mittel
    pub line: f32,
    since: f32,
    version: u64,
}
fn mean(map: &Damp, l: &Line) -> f32 {
    let n = l.t.len().div_ceil(3).max(1) as f32;
    l.t.iter().enumerate().step_by(3).map(|(i, t)| map.at(i as f32 * l.step, *t)).sum::<f32>() / n
}
impl Garage {
    pub(super) fn dry_line(&mut self, w: &World) {
        let (wet, now) = (w.weather.wet.max(w.weather.puddles), &w.weather.now);
        if wet < WET || self.own_road().is_none() || self.cars.values().any(|v| v.ahead.is_some()) {
            self.damp = None;
            return;
        }
        if w.fx.muted || self.plays() {
            return;
        }
        let Some(t) = self.track.clone() else { return };
        for v in self.cars.values().filter(|v| !v.led && v.car.s.vel.length_squared() > 4.0) {
            for (i, o) in v.car.out.wheels.iter().enumerate().filter(|(_, o)| o.touching && o.who == 0) {
                let Some(at) = t.road.place(o.at) else { continue };
                let d = self.damp.get_or_insert_with(|| {
                    let wide = t.road.list.iter().map(|s| s.half).fold(0.0, f32::max);
                    let map = Damp::new(t.road.len, wide + 0.5);
                    Box::new(Drier { map, seen: None, line: 0.0, since: OFTEN, version: 0 })
                });
                d.map.roll(at.s, at.t, v.car.s.vel.length() * w.dt, v.make.desc.axle(i).width);
            }
        }
        let line = self.cars.values().find_map(|v| v.line.clone());
        let Some(d) = &mut self.damp else { return };
        d.since += w.dt;
        if d.since < OFTEN {
            return;
        }
        let falls = now.rain + now.hail * 0.4;
        if falls > 0.0 {
            d.map.rain((-falls * d.since / SOON).exp());
        }
        d.since = 0.0;
        d.version += 1;
        d.line = line.map_or(0.0, |l| mean(&d.map, &l));
        let (wide, high) = (d.map.wide as u32, d.map.high as u32);
        let (data, step) = (d.map.bytes(), d.map.step as u32);
        d.seen = Some(Arc::new(Drying { data, wide, high, step, version: d.version }));
    }
}
