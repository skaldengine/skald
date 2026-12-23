//! Was die Welt vom Netz weiß: wo noch jemand spielt, den hier keine Kamera zeigt, und was das Netz über Neues erfahren
//! will. Ohne Verbindung ist alles leer.
use super::{World, zone::JUMP};
use crate::scene::{EntityDesc, ZoneDesc};
use glam::Vec3;

/// Kameras stehen hinter ihren Figuren. So viel früher kommt eine Zone, von der hier nur die Figur bekannt ist
const EARLY: f32 = 12.0;

#[derive(Default)]
pub struct Others {
    at: Vec<Spot>,
    /// Rechnen alle alles, muss überall dasselbe da sein: Zonen kommen dann mit der Szene und bleiben
    pub everywhere: bool,
    /// Was seit dem letzten Abholen entstand
    pub births: Option<Vec<(u32, Box<EntityDesc>)>>,
    /// Zonen, die seitdem kamen oder gingen
    pub zones: Option<Vec<(usize, bool)>>,
}
/// Platz und Ort eines Mitspielers. `fresh`: Er ist eben erst dorthin gekommen und darf nicht ins Leere fallen
struct Spot {
    seat: usize,
    at: Vec3,
    fresh: bool,
}
impl Others {
    /// Platz, Ort und ob dort jemand steht. Wer nur zusieht, kann warten
    pub fn set(&mut self, new: impl Iterator<Item = (usize, Vec3, bool)>) {
        let old = std::mem::take(&mut self.at);
        let near = |seat, at: Vec3| old.iter().any(|o| o.seat == seat && o.at.distance(at) <= JUMP);
        self.at.extend(new.map(|(seat, at, stands)| Spot { seat, at, fresh: stands && !near(seat, at) }));
    }
    /// Niemand will mehr etwas wissen
    pub fn sleep(&mut self) {
        (self.births, self.zones) = (None, None);
        self.at.clear();
    }
    pub(super) fn distance(&self, z: &ZoneDesc) -> f32 {
        if self.everywhere {
            return 0.0;
        }
        self.at.iter().map(|o| (z.distance(o.at) - EARLY).max(0.0)).fold(f32::MAX, f32::min)
    }
    /// Steht jemand plötzlich in dieser Zone?
    pub(super) fn hurry(&self, z: &ZoneDesc) -> bool {
        self.at.iter().any(|o| o.fresh && z.distance(o.at) <= z.near)
    }
}
impl World {
    /// Dinge aus der Datei einer Zone, die ganz da ist: Nummer hier und Nummer in der Datei. Nach der zweiten geordnet
    pub fn zone_things(&self, zone: usize) -> &[(u32, u32)] {
        self.zones.get(zone).map_or(&[], |z| z.things())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_appears_in_a_zone_does_not_wait_for_it() {
        let z = ZoneDesc { scene: "a".into(), pos: Vec3::ZERO, size: [20.0; 2], near: 30.0, stand_in: String::new() };
        let mut o = Others::default();
        assert!(o.distance(&z) == f32::MAX && !o.hurry(&z));
        o.set([(1, Vec3::X * 60.0, true), (2, Vec3::X * 500.0, true)].into_iter());
        assert!(o.distance(&z) == 50.0 - EARLY && !o.hurry(&z));
        o.set([(1, Vec3::X * 5.0, true)].into_iter());
        assert!(o.distance(&z) == 0.0 && o.hurry(&z));
        o.set([(1, Vec3::X * 7.0, true)].into_iter());
        assert!(!o.hurry(&z));
        // Eine Kamera allein drängt nie
        o.set([(3, Vec3::ZERO, false)].into_iter());
        assert!(o.distance(&z) == 0.0 && !o.hurry(&z));
    }
}
