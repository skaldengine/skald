//! Was Räder hinterlassen: Rauch, Staub, Gischt, Funken und Gummi auf der Straße.
use super::{Garage, crash::sparks};
use crate::{fx::FxDesc, world::World};
use glam::Vec3;
use skald_drive::smooth;
use skald_render::Rubber;
use std::sync::{Arc, RwLock};

/// Weiter weg sieht niemand mehr hin
const FAR: f32 = 160.0;

#[derive(Default)]
pub struct Marks {
    /// Gummi auf der Strecke, erst da, wenn das erste Rad rutscht
    pub rubber: Option<Arc<RwLock<Rubber>>>,
    /// Angefangene Teilchen je Rad, damit auch wenige gleichmäßig kommen
    owed: std::collections::BTreeMap<(u32, u8), f32>,
}

impl Marks {
    pub(super) fn forget(&mut self, car: u32) {
        self.owed.retain(|k, _| k.0 != car);
    }
}
impl Garage {
    pub(super) fn trace(&mut self, w: &mut World) {
        // Der Würfel fällt in jedem Schritt, auch beim Nachrechnen: Aus ihm kommen Fehler der Fahrer und wohin Teile
        // fliegen, und die müssen auf jedem Rechner dieselben sein
        self.dice();
        // Beim Nachrechnen eines Netzspiels liegt der Gummi schon auf der Straße
        if w.fx.muted {
            return;
        }
        self.steam(w);
        // Auf dem Band rutscht, wer seinen Strich schon gezogen hat
        let film = self.plays();
        for (id, v) in &self.cars {
            let at = v.car.s.pos.as_vec3();
            let far = at.distance(w.eye_near(at));
            let speed = v.car.s.vel.length();
            for (i, o) in v.car.out.wheels.iter().enumerate().filter(|(_, o)| o.touching) {
                let s = self.surfaces.get(o.surface);
                let wet = o.wet.min(1.0);
                let width = v.make.desc.axle(i).width;
                let press = (o.load / (v.make.desc.mass * 2.45)).min(2.0);
                // Gummi: nur was über die beste Haftung hinaus gleitet
                let slip = smooth(0.95, 1.9, o.slip) * smooth(0.6, 3.5, o.slide) * press.min(1.3);
                let dark = slip * s.mark * (1.0 - s.loose) * (1.0 - 0.8 * wet);
                if dark > 0.02
                    && !film
                    && o.who == 0
                    && let Some(t) = self.track.as_ref().filter(|t| !t.road.desc.on_land())
                    && let Some(at) = t.road.place(o.at)
                {
                    let r = self.marks.rubber.get_or_insert_with(|| {
                        let wide = t.road.list.iter().map(|s| s.half).fold(0.0, f32::max);
                        Arc::new(RwLock::new(Rubber::new(t.road.len, wide + 1.2)))
                    });
                    let ahead = t.road.at(at.s).t;
                    let (long, side) = (Vec3::new(ahead.x, 0.0, ahead.y), Vec3::new(-ahead.y, 0.0, ahead.x));
                    let go = v.car.s.vel * w.dt;
                    r.write().unwrap().paint([at.s, at.t], [go.dot(long), go.dot(side)], width * 0.86, dark);
                }
                if far > FAR {
                    continue;
                }
                let near = 1.0 - smooth(FAR * 0.5, FAR, far);
                // Rauch auf festem Boden, Staub auf losem, Gischt auf nassem
                let smoke = (o.slide - 3.0).max(0.0) * slip * (1.0 - s.loose) * (1.0 - wet) * 2.6;
                let dust = s.dust * (1.0 - 0.9 * wet) * (speed * 0.35 + o.slide * 2.2);
                let spray = wet * smooth(6.0, 26.0, speed) * (12.0 + 26.0 * (o.wet - 1.0).clamp(0.0, 1.5));
                let back = -v.car.s.vel.normalize_or_zero();
                let up = o.normal;
                for (k, much) in [smoke, dust, spray].into_iter().enumerate() {
                    let owed = self.marks.owed.entry((*id, (i * 3 + k) as u8)).or_default();
                    *owed = (*owed + much.min(60.0) * near * w.dt).min(6.0);
                    let n = owed.floor();
                    *owed -= n;
                    if n < 1.0 {
                        continue;
                    }
                    w.puff(&puff(k, o.at, v.car.s.vel, back, o.flow, up, s.color, width), n as u32);
                }
                if s.loose > 0.3
                    && o.slide > 4.0
                    && far < 60.0
                    && (o.slide * 0.6 * w.dt) > self.seed as f32 % 97.0 / 97.0
                {
                    w.puff(&stones(o.at, o.flow, up, s.color), 2);
                }
            }
            if let Some(c) = v.car.out.scrape
                && c.vel.length() > 5.0
                && far < FAR
                && self.surfaces.get(c.surface).loose < 0.3
            {
                sparks(w, c.at, c.normal, c.vel, (c.vel.length() / 40.0).min(1.0));
            }
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn puff(k: usize, at: Vec3, vel: Vec3, back: Vec3, flow: Vec3, up: Vec3, color: [f32; 3], width: f32) -> FxDesc {
    let [r, g, b] = color;
    let base =
        FxDesc { pos: at + up * 0.08, area: Vec3::new(width, 0.05, width) * 0.5, wind: 0.6, ..Default::default() };
    match k {
        0 => FxDesc {
            vel: vel * 0.22 + flow * 0.12 + up * 0.7,
            spread: 0.55,
            size: 0.28,
            grow: 6.5,
            life: 1.9,
            drag: 1.4,
            color: [0.78, 0.79, 0.82, 0.16],
            ..base
        },
        1 => FxDesc {
            vel: vel * 0.25 + flow * 0.25 + up * 1.1,
            spread: 0.8,
            size: 0.30,
            grow: 7.0,
            life: 2.4,
            drag: 1.3,
            gravity: 0.15,
            color: [r, g, b, 0.22],
            ..base
        },
        _ => FxDesc {
            kind: "gischt".into(),
            vel: vel * 0.45 + back * 2.0 + up * 2.2,
            spread: 1.3,
            size: 0.10,
            grow: 5.0,
            life: 0.75,
            gravity: 4.0,
            drag: 1.8,
            color: [0.8, 0.85, 0.9, 0.18],
            ..base
        },
    }
}
fn stones(at: Vec3, flow: Vec3, up: Vec3, color: [f32; 3]) -> FxDesc {
    FxDesc {
        kind: "brocken".into(),
        pos: at + up * 0.05,
        vel: flow * 0.7 + up * 2.6,
        spread: 1.8,
        size: 0.018,
        life: 1.2,
        gravity: 9.8,
        drag: 0.1,
        color: [color[0], color[1], color[2], 1.0],
        ..Default::default()
    }
}
