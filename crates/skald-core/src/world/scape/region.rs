//! Gegenden eines Landes: Stimmung, Wetter und Klang folgen der Kamera, Skripte erfahren, wo sie ist. Rechnen alle
//! Mitspieler dasselbe Spiel, folgen Wetter und Skripte der ersten Figur, sonst wäre es bei jedem anders.
use super::Scape;
use crate::world::{AudioCmd, Event, Ring, World};
use glam::{Vec3, Vec3Swizzles};

/// Alle so viele Bilder wird nachgesehen
const EVERY: u32 = 12;
/// Drin ab, draußen ab. Dazwischen ändert sich nichts
const IN: f32 = 0.55;
const OUT: f32 = 0.45;
/// So lange zieht das Wetter einer Gegend herauf
const FRONT: f32 = 25.0;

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
        let (here, ear) = (self.common_eye(), self.cam.pos);
        let Some(s) = self.scape.as_mut().filter(|s| !s.country.land.desc.region.is_empty()) else { return };
        s.region_tick = s.region_tick.wrapping_add(1);
        if s.region_tick % EVERY != 1 {
            return;
        }
        let country = s.country.clone();
        let all = &country.land.desc.region;
        let mut share = vec![0f32; all.len()];
        country.land.regions(here.xz()).for_each(|(i, k)| share[i] = k);
        // Hören soll es jeder dort, wo er selbst ist
        let mut loud = share.clone();
        if here != ear {
            loud.fill(0.0);
            country.land.regions(ear.xz()).for_each(|(i, k)| loud[i] = k);
        }
        for (i, r) in all.iter().enumerate() {
            let was = s.inside.contains(&i);
            if share[i] > IN && !was || share[i] < OUT && was {
                if was {
                    s.inside.remove(&i)
                } else {
                    s.inside.insert(i)
                };
                self.events.push(Event::Region { name: r.name.clone(), here: !was });
            }
            if !r.sound.is_empty() {
                let vol = if loud[i] < 0.01 { 0.0 } else { loud[i] * r.volume };
                let (key, how) = (format!("region {i}"), Ring { outside: true, ..Ring::default() });
                self.audio.push(AudioCmd::Loop { key, name: r.sound.clone(), vol, fade: 0.8, how });
            }
        }
        // Von mehreren bestimmt die erste das Wetter, die eines hat
        let ruler = (0..all.len()).find(|i| all[*i].weather.is_some() && s.inside.contains(i));
        if ruler == s.ruler {
            return;
        }
        s.ruler = ruler;
        if let Some(d) = &self.scene.weather {
            let name = ruler.map_or_else(|| d.state.clone(), |i| state(&all[i].name));
            if let Err(e) = self.set_weather(&name, FRONT) {
                log::warn!("{e:#}");
            }
        }
    }
}
