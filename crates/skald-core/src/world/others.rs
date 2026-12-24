//! Was die Welt vom Netz weiß: wo noch jemand spielt, den hier keine Kamera zeigt, was hier ein anderer entscheidet,
//! und was das Netz über Neues erfahren will. Ohne Verbindung ist alles leer.
use super::{Calls, World, zone::JUMP};
use crate::scene::{EntityDesc, ZoneDesc};
use glam::Vec3;
use skald_land::Dig;
use std::collections::{BTreeMap, HashSet};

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
    /// Es gibt Gäste, die von Brüchen und Gefälltem hören wollen
    pub tell: bool,
    /// Zerbrochenes, Angeschlagenes oder Geflicktes, dazu Ort und Stoß des letzten Schlags
    pub breaks: BTreeMap<u32, Option<(Vec3, Vec3)>>,
    pub plants: Vec<u64>,
    /// Was seitdem gegraben wurde, der Reihe nach
    pub digs: Vec<Dig>,
    /// Was gerade gesagt wird
    pub calls: Calls,
    /// Nummern davor stehen in der Szene
    first: Option<u32>,
    /// Hier entscheidet der Server über alles, was er kennt
    server: Option<Known>,
}
/// Dinge, die auch der Server hat
#[derive(Default)]
struct Known {
    /// Nummern davor stehen in der Szene
    first: u32,
    /// Von ihm erzeugt
    made: HashSet<u32>,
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
        (self.births, self.zones, self.tell) = (None, None, false);
        self.at.clear();
    }
    /// Bestimmt der Server über dieses Ding?
    pub(super) fn leads(&self, w: &World, id: u32) -> bool {
        let of_zone = || w.zones.iter().any(|z| z.things().iter().any(|t| t.0 == id));
        self.server.as_ref().is_some_and(|k| id < k.first || k.made.contains(&id) || of_zone())
    }
    pub(crate) fn follows(&self) -> bool {
        self.server.is_some()
    }
    /// Der Server hat dieses Ding erzeugt
    pub fn made(&mut self, id: u32) {
        self.server.iter_mut().for_each(|k| k.made.extend([id]));
    }
    pub(super) fn broke(&mut self, id: u32, hit: Option<(Vec3, Vec3)>) {
        if self.tell {
            self.breaks.insert(id, hit);
        }
    }
    /// Es hält noch, klafft aber weiter. Ein Bruch im selben Bild sagt mehr
    pub(super) fn cracked(&mut self, id: u32) {
        if self.tell {
            self.breaks.entry(id).or_insert(None);
        }
    }
    pub(super) fn felled(&mut self, plant: u64) {
        self.plants.extend(self.tell.then_some(plant));
    }
    pub(super) fn dug(&mut self, d: Dig) {
        self.digs.extend(self.tell.then_some(d));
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
    /// Ab jetzt gilt, was der Server über die Dinge dieser Szene sagt, oder wieder, was hier geschieht
    pub fn follow_server(&mut self, on: bool) {
        let first = self.first_free();
        self.others.server = on.then(|| Known { first, ..Default::default() });
    }
    /// Alle Nummern davor kamen mit der Szene, bei allen dieselben. Zuerst gefragt, bevor ihre erste Zone kommt
    pub fn first_free(&mut self) -> u32 {
        *self.others.first.get_or_insert(self.next)
    }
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
