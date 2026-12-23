//! Stoff als Punktnetz (XPBD mit vielen kleinen Schritten): Umhänge, Fahnen, Banner, Zelte, Tischtücher.
mod make;
mod shape;
mod solve;
#[cfg(test)]
mod tests;

pub use make::PinDesc;

use crate::phys::End;
use glam::{Quat, Vec3};
use skald_asset::weave::Weave;
use std::sync::Arc;

/// Knochenform für die Karte: Drehung, dualer Teil, Größe
pub type Dq = [[f32; 4]; 3];

#[derive(Clone, Copy, Debug)]
struct Edge {
    a: u32,
    b: u32,
    len: f32,
    /// Nachgiebigkeit in m/N
    soft: f32,
    /// Hält die Spitzen zweier Dreiecke auseinander, statt eine echte Kante zu sein
    bend: bool,
}
/// Woran ein festgemachter Punkt hängt
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// Punkt der Welt
    World,
    /// Ding oder Knochen, `at` liegt in seinen Achsen
    Thing(End),
    /// Körper der Figur, die ihn trägt
    Wearer,
}
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub knot: u32,
    pub to: Hold,
    pub at: Vec3,
    /// Gruppe aus der Beschreibung, zum Lösen
    pub group: u32,
}
/// Fester Körper, gegen den Stoff fällt: Kapsel jetzt und im letzten Bild
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub a: [Vec3; 2],
    pub b: [Vec3; 2],
    pub r: f32,
}
/// Fläche, die ein Punkt nicht durchdringen darf
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub knot: u32,
    pub at: Vec3,
    pub normal: Vec3,
    pub vel: Vec3,
}
/// Was in einem Bild auf den Stoff wirkt
pub struct Air<'a> {
    pub dt: f32,
    pub time: f32,
    pub gravity: Vec3,
    pub wind: Vec3,
    pub limbs: &'a [Limb],
    pub walls: &'a [Wall],
}

/// Ein Stück Stoff in der Welt
#[derive(Clone)]
pub struct Cloth {
    pub weave: Arc<Weave>,
    pub p: Vec<Vec3>,
    pub v: Vec<Vec3>,
    old: Vec<Vec3>,
    /// Kehrwert der Masse, 0 = festgemacht
    w: Vec<f32>,
    heft: Vec<f32>,
    edges: Vec<Edge>,
    /// Wie im Netz, aber alle gleich herum
    tris: Vec<[u32; 3]>,
    pub pins: Vec<Pin>,
    /// Name jeder Gruppe von festen Punkten
    pub groups: Vec<String>,
    /// Ziele der festen Punkte: letztes Bild und dieses
    goal: Vec<[Vec3; 2]>,
    /// Nächster fester Punkt und wie weit weg der Stoff reicht
    tether: Vec<(u32, f32)>,
    /// Zerrissene Dreiecke, ein Bit je Dreieck. Leer, solange er ganz ist
    pub torn: Vec<u32>,
    /// Ruhelage der Punkte: Normale und Nachbar, daraus kommt ihre Drehung
    rest: Vec<(Quat, u32)>,
    pub scale: f32,
    /// Lage aller Punkte als Knochen, für dieses und das letzte Bild
    pub bones: Vec<Dq>,
    pub wind: f32,
    pub tear: f32,
    /// Neue Risse seit der letzten Nachfrage
    pub rips: Vec<Vec3>,
}

impl Cloth {
    pub fn len(&self) -> usize {
        self.p.len()
    }
    pub fn is_empty(&self) -> bool {
        self.p.is_empty()
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.p.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)))
    }
    pub fn faces(&self) -> &[[u32; 3]] {
        &self.tris
    }
    /// Kanten, die noch halten
    pub fn threads(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        self.edges.iter().filter(|e| !e.bend).map(|e| (self.p[e.a as usize], self.p[e.b as usize]))
    }
    pub fn is_torn(&self, t: usize) -> bool {
        self.torn.get(t / 32).is_some_and(|w| w >> (t % 32) & 1 != 0)
    }
}
