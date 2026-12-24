//! Was lose auf Schnee, Schlamm und Sand liegt, sinkt ein, kommt schwer voran und hinterlässt Spuren: Kisten, Fässer,
//! Trümmer und Gestürzte. Für Füße siehe `tick/traces.rs`, für Räder `cars/ruts.rs`.
mod marks;

use super::World;
use crate::{
    cars::snow,
    land::Country,
    phys::{Give, Press},
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::Dug;
use skald_render::{Marks, Stamp};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Kante eines gemerkten Felds in Metern, und wie viele gemerkt bleiben
const CELL: f32 = 0.5;
const KNOWN: usize = 8192;
/// Weiter von jeder Kamera weg hinterlässt nichts mehr eine Spur, und so viele kommen höchstens in einem Bild dazu
const FAR: f32 = 80.0;
const MOST: usize = 12;
/// Kleineres sieht man im Schnee nicht, m
const SMALL: f32 = 0.05;
/// Nach mehr als so vielen Metern gehört der nächste Abdruck nicht mehr zur selben Spur
const GAP: f32 = 2.0;

#[derive(Default)]
pub struct Mire {
    /// Wie tief Felder nachgeben. Was herauskommt, hängt nie davon ab, was gerade gemerkt ist
    known: HashMap<(i32, i32), f32>,
    /// Von welchem Land sie sind, und was darin gegraben war
    of: usize,
    dug: Option<Arc<Dug>>,
    /// Wo jemand zuletzt seinen Abdruck ließ, solange er den Boden berührt
    last: HashMap<u32, Vec2>,
    /// Alle Abdrücke, auch von Füßen und Rädern
    pub(super) marks: Arc<Mutex<Marks>>,
}
impl Mire {
    /// Vor dem ersten [`Self::soft`] eines Bildes
    fn dig(&mut self, dug: Option<&Arc<Dug>>) {
        if self.dug.as_ref().map(Arc::as_ptr) != dug.map(Arc::as_ptr) {
            self.dug = dug.cloned();
            self.known.clear();
        }
    }
    fn soft(&mut self, c: &Country, p: Vec2) -> f32 {
        let of = std::ptr::from_ref(c) as usize;
        if self.of != of || self.known.len() >= KNOWN {
            self.known.clear();
            self.of = of;
        }
        let key = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
        let mid = Vec2::new(key.0 as f32 + 0.5, key.1 as f32 + 0.5) * CELL;
        let dug = self.dug.as_deref();
        *self.known.entry(key).or_insert_with(|| c.soft(Vec3::new(mid.x, 0.0, mid.y), dug))
    }
}
impl World {
    /// Vor dem Rechenschritt
    pub(crate) fn sink_in(&mut self) {
        let white = snow(self)[1] >= 1.0;
        let land = self.scape.as_ref().map(|s| s.country.clone());
        let land = land.filter(|c| c.land.desc.ground.iter().any(|g| g.soft > 0.002));
        if !white && land.is_none() {
            self.phys.firm();
            return;
        }
        let snow = match self.scene.weather {
            _ if !white => 0.0,
            Some(_) => (self.weather.snow_depth * 0.8).min(0.12),
            None => 0.06,
        };
        let Self { phys, mire, dt, height, .. } = self;
        mire.dig(height.as_ref().and_then(|h| h.dug()));
        let give = |p: Vec3| Give { soil: land.as_ref().map_or(0.0, |c| mire.soft(c, p.xz())), snow };
        let on = phys.mire(*dt, give);
        // Beim Nachrechnen eines Netzspiels sind die Spuren schon da, und ohne Bild sieht sie niemand
        if !self.fx.muted && !self.blind {
            self.mark(on);
        }
    }
    fn mark(&mut self, on: Vec<Press>) {
        let last = std::mem::take(&mut self.mire.last);
        let mut left = MOST;
        for p in on {
            let (at, was) = (p.pos.xz(), last.get(&p.key).copied());
            let gone = was.map_or(f32::MAX, |w| w.distance(at));
            // So fein, dass sich die Abdrücke überdecken
            let due = gone > (p.half.min_element() * 0.7).max(0.1);
            let seen = p.deep > 0.003 && p.half.max_element() > SMALL && p.pos.distance(self.eye_near(p.pos)) < FAR;
            if !due || !seen || left == 0 {
                self.mire.last.extend(was.map(|w| (p.key, w)));
                continue;
            }
            left -= 1;
            self.mire.last.insert(p.key, at);
            let (mid, way) = match was {
                Some(w) if gone < GAP => ((w + at) * 0.5, (at - w) / gone),
                _ => (at, Vec2::X),
            };
            let run = if gone < GAP { gone * 0.5 } else { 0.0 };
            // Halbe Breite quer zu einer Richtung, wie bei einer Ellipse
            let wide = |d: Vec2| (d * p.half).length() * 0.9;
            let (len, width) = (wide(way) + run, wide(way.perp()));
            self.stamp(Stamp { pos: mid.into(), dir: way.into(), len, width, depth: p.deep, pack: 0.85 });
        }
    }
}
