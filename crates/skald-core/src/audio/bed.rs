//! `[[sound.ambience]]`: Grundgeräusche nach Ort und Umständen, dazu zufällige Einzelheiten in der Umgebung.
use super::{
    Audio,
    emit::holds,
    item::{Owner, Place},
};
use crate::{
    scene::{AmbienceDesc, DetailDesc},
    world::{Ring, World},
};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Beds {
    all: Vec<AmbienceDesc>,
    key: u64,
    /// Zeit bis zur nächsten Einzelheit: Grundgeräusch, Nummer
    next: HashMap<(usize, usize), f32>,
}
impl Beds {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
/// 1 im Gebiet, zum Rand hin weich weniger
fn share(d: &AmbienceDesc, p: Vec3) -> f32 {
    if d.size == Vec3::ZERO {
        return 1.0;
    }
    let off = ((p - d.pos).abs() - d.size * 0.5).max(Vec3::ZERO).length();
    (1.0 - off / d.edge.max(0.01)).clamp(0.0, 1.0)
}
impl Audio {
    pub(super) fn run_beds(&mut self, w: &World, dt: f32) {
        if self.beds.key != w.zone_key() {
            self.beds.key = w.zone_key();
            self.beds.all = w.places().flat_map(|s| s.sound.ambience.clone()).collect();
            // Was mit seiner Zone ging, nennt unten niemand mehr
            let all = &self.beds.all;
            let gone = |k: usize| all.get(k).is_none_or(|d| d.sound.is_empty());
            for i in &mut self.items {
                if matches!(i.owner, Owner::Bed(k, gap) if gone(k) || gap && !all[k].outside) && !i.leaving {
                    i.leave(2.0);
                }
            }
        }
        if self.beds.all.is_empty() {
            return;
        }
        let mut beds = std::mem::take(&mut self.beds);
        for (k, d) in beds.all.iter().enumerate() {
            // Auf einem geteilten Bildschirm zählt, wer am weitesten drinnen ist
            let here = w.other_ears().fold(share(d, self.ear.pos), |a, o| a.max(share(d, o.0)));
            let on = here > 0.0 && holds(&d.when, &self.values);
            if !d.sound.is_empty() {
                let vol = if on { d.vol * here } else { 0.0 };
                self.bed(k, d, vol, w);
            }
            for (n, x) in d.detail.iter().enumerate().filter(|_| on) {
                let first = self.rng.f() * x.every[1];
                let t = beds.next.entry((k, n)).or_insert(first);
                *t -= dt;
                if *t <= 0.0 {
                    *t = self.rng.range(x.every[0], x.every[1].max(x.every[0]));
                    if self.rng.f() < here && holds(&x.when, &self.values) {
                        self.detail(x, d.vol, w);
                    }
                }
            }
        }
        self.beds = beds;
    }
    fn bed(&mut self, k: usize, d: &AmbienceDesc, vol: f32, w: &World) {
        let how = Ring { values: d.values, ..Default::default() };
        let own = [false, true].map(|gap| Owner::Bed(k, gap));
        if d.outside {
            return self.surround(own, &d.sound, vol, d.fade, &how, w);
        }
        let [own, _] = own;
        if vol > 0.0 { self.keep(own, &d.sound, vol, d.fade, &how, w) } else { self.stop(&own, d.fade) }
    }
    /// Was draußen überall klingt: rundherum, wo der Himmel offen ist, und drinnen aus den Öffnungen
    pub(super) fn surround(&mut self, own: [Owner; 2], name: &str, vol: f32, fade: f32, how: &Ring, w: &World) {
        // Ohne Raum gibt es nur den Anteil rundherum
        let room = w.acoustics.is_some();
        let parts = own.into_iter().zip([Place::Flat, Place::Outside]);
        for (owner, place) in parts.take(1 + room as usize) {
            if vol <= 0.0 {
                self.stop(&owner, fade);
                continue;
            }
            self.keep(owner.clone(), name, vol, fade, how, w);
            if let Some(i) = self.items.iter_mut().find(|i| i.owner == owner && !i.leaving) {
                i.sky = room && matches!(place, Place::Flat);
                i.place = place;
            }
        }
    }
    /// Irgendwo in der Umgebung, aber nie im Boden
    fn detail(&mut self, d: &DetailDesc, vol: f32, w: &World) {
        let mut any = |r: [f32; 2]| self.rng.range(r[0], r[1]);
        let (a, l, up) = (any([0.0, std::f32::consts::TAU]), any(d.distance), any(d.height));
        let (loud, pitch) = (any(d.vol), any(d.pitch));
        let mut p = self.ear.pos + Vec3::new(a.cos() * l, up, a.sin() * l);
        if w.acoustics.is_none() {
            p.y = p.y.max(w.surface(p.x, p.z) + 0.3);
        }
        let how = Ring {
            pos: Some(p),
            vol: Some(vol * loud),
            pitch: Some(pitch),
            size: d.size.or(Some(3.0)),
            range: d.range,
            bus: self.book.sound.get(&d.sound).and_then(|r| r.bus.clone()).or(Some("ambience".into())),
            ..Default::default()
        };
        self.play(&d.sound, &how, w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn places_have_soft_edges() {
        let d = AmbienceDesc { size: Vec3::new(10.0, 10.0, 10.0), edge: 4.0, ..Default::default() };
        assert_eq!(share(&d, Vec3::new(4.0, 0.0, 0.0)), 1.0);
        assert!((share(&d, Vec3::new(7.0, 0.0, 0.0)) - 0.5).abs() < 1e-5);
        assert_eq!(share(&d, Vec3::new(10.0, 0.0, 0.0)), 0.0);
    }
}
