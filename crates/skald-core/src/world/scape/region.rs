//! Gegenden eines Landes: Stimmung, Wetter und Klang folgen der Kamera, Skripte erfahren, wo sie ist. Rechnen alle
//! Mitspieler dasselbe Spiel, folgen Wetter und Skripte der ersten Figur, sonst wäre es bei jedem anders.
use super::Scape;
use crate::world::{AudioCmd, Event, Ring, World};
use glam::{Vec3, Vec3Swizzles};
use std::{collections::HashSet, iter::once};

/// Alle so viele Bilder wird nachgesehen
const EVERY: u32 = 12;
/// Drin ab, draußen ab. Dazwischen ändert sich nichts
const IN: f32 = 0.55;
const OUT: f32 = 0.45;
/// So lange zieht das Wetter einer Gegend herauf
const FRONT: f32 = 25.0;

/// Eine Kamera und die Gegenden um sie
#[derive(Clone, Default)]
pub struct Place {
    inside: HashSet<usize>,
    /// Diese bestimmt ihr Wetter
    ruler: Option<usize>,
    /// Sie hat sich schon einmal umgesehen
    known: bool,
}

impl Scape {
    /// Stimmungen an dieser Stelle mit ihrem Anteil
    pub fn moods(&self, at: Vec3) -> Vec<(&str, f32)> {
        let all = &self.country.land.desc.region;
        if all.iter().all(|r| r.mood.is_empty()) {
            return vec![];
        }
        let here = self.country.land.regions(at.xz()).filter(|r| !all[r.0].mood.is_empty());
        here.map(|(i, k)| (all[i].mood.as_str(), k)).collect()
    }
    /// Namen der Gegenden an dieser Stelle, die stärkste zuerst
    pub fn names(&self, at: Vec3) -> Vec<&str> {
        let mut v: Vec<_> = self.country.land.regions(at.xz()).filter(|r| r.1 >= 0.5).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.iter().map(|r| self.country.land.desc.region[r.0].name.as_str()).collect()
    }
}
/// So heißt das Wetter einer Gegend unter den Lagen der Szene
pub fn state(region: &str) -> String {
    format!("region {region}")
}
impl World {
    pub(crate) fn tend_regions(&mut self) {
        // Jede Kamera für sich, in einer Runde für alle nur die erste Figur
        let common = self.base.is_some().then(|| self.common_eye());
        let count = if common.is_some() { 1 } else { self.panes.count() };
        let Some(s) = self.scape.as_mut().filter(|s| !s.country.land.desc.region.is_empty()) else { return };
        s.region_tick = s.region_tick.wrapping_add(1);
        if s.region_tick % EVERY != 1 && s.places.len() == count {
            return;
        }
        let country = s.country.clone();
        let all = &country.land.desc.region;
        s.places.resize_with(count, Place::default);
        // So viele kennen sich schon aus, und so viele haben schon ihr eigenes Wetter
        let (old, apart) = (s.places.iter().take_while(|p| p.known).count(), self.weather.apart());
        // Klänge hören alle vor diesem Bildschirm zusammen, also so laut, wie es für die nächste Kamera ist
        let ears: Vec<Vec3> = once(self.cam.pos).chain(self.panes.more.iter().map(|m| m.0.pos)).collect();
        let mut loud = vec![0f32; all.len()];
        for ear in &ears {
            country.land.regions(ear.xz()).for_each(|(i, k)| loud[i] = loud[i].max(k));
        }
        // Was jede Kamera erfährt
        let eyes = common.map_or(ears, |c| vec![c]);
        let mut turns: Vec<(usize, Option<usize>, bool)> = vec![];
        for (view, eye) in eyes.into_iter().enumerate() {
            let first = s.places[0].ruler;
            let p = &mut s.places[view];
            let mut share = vec![0f32; all.len()];
            country.land.regions(eye.xz()).for_each(|(i, k)| share[i] = k);
            for (i, r) in all.iter().enumerate() {
                let was = p.inside.contains(&i);
                if share[i] > IN && !was || share[i] < OUT && was {
                    if was {
                        p.inside.remove(&i)
                    } else {
                        p.inside.insert(i)
                    };
                    self.events.push(Event::Region { name: r.name.clone(), here: !was, view });
                }
            }
            // Von mehreren bestimmt die erste das Wetter, die eines hat
            let ruler = (0..all.len()).find(|i| all[*i].weather.is_some() && p.inside.contains(i));
            // Eine neue Kamera sieht zuerst das Wetter der ersten
            let slow = p.known || view < apart;
            let before = if slow { p.ruler } else { first };
            if ruler != before {
                turns.push((view, ruler, slow));
            }
            (p.ruler, p.known) = (ruler, true);
        }
        for (i, r) in all.iter().enumerate().filter(|r| !r.1.sound.is_empty()) {
            let vol = if loud[i] < 0.01 { 0.0 } else { loud[i] * r.volume };
            let (key, how) = (format!("region {i}"), Ring { outside: true, ..Ring::default() });
            self.audio.push(AudioCmd::Loop { key, name: r.sound.clone(), vol, fade: 0.8, how });
        }
        let Some(d) = self.scene.weather.as_ref().filter(|_| !turns.is_empty()) else { return };
        let plain = d.state.clone();
        for (view, ruler, slow) in turns {
            // Ab jetzt unterscheiden sie sich: Jede behält das Wetter, das sie eben noch sah. Wer neu ist, beginnt mit dem
            // neuen der ersten
            self.weather.part(if view == 0 { old } else { self.panes.count() });
            let name = ruler.map_or_else(|| plain.clone(), |i| state(&all[i].name));
            if let Err(e) = self.set_weather_of(view, &name, if slow { FRONT } else { 0.0 }) {
                log::warn!("{e:#}");
            }
        }
    }
    /// Das Wetter der Szene begann von vorn: Wer schon in einer Gegend ist, hat gleich wieder ihres
    pub(crate) fn renew_regions(&mut self) {
        let Some(s) = &self.scape else { return };
        let country = s.country.clone();
        let rulers: Vec<Option<usize>> = s.places.iter().map(|p| p.ruler).collect();
        if rulers.iter().all(Option::is_none) {
            return;
        }
        self.weather.part(rulers.len());
        for (view, i) in rulers.into_iter().enumerate() {
            let Some(r) = i.and_then(|i| country.land.desc.region.get(i)) else { continue };
            if let Err(e) = self.set_weather_of(view, &state(&r.name), 0.0) {
                log::warn!("{e:#}");
            }
        }
    }
}
