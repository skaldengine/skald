//! Was in einem Bild für alle Körperteile einer Figur gilt.
use super::{animator::Input, rig::Rig, tread::Probe};
use glam::{Quat, Vec3};

/// Eine Bewegung der Füße, für Schritte, Spuren und Geräusche.
#[derive(Clone, Copy, Debug)]
pub struct Footfall {
    pub pos: Vec3,
    pub yaw: f32,
    pub right: bool,
    pub force: f32,
    /// Ding, auf dem er steht, 0 = Gelände
    pub on: u32,
}
/// Höhe und Normale des Bodens an einer Stelle
pub(super) type Ground<'a> = &'a dyn Fn(f32, f32) -> (f32, Vec3);
pub(super) struct Frame<'a> {
    pub rig: &'a Rig,
    pub i: &'a Input,
    pub dt: f32,
    pub ground: Ground<'a>,
    /// Ertastet feste Körper unter den Füßen. Fehlt, wo keine in der Nähe sind
    pub probe: Option<Probe<'a>>,
    /// Meter in der Welt je Meter in der Pose
    pub u: f32,
    /// Blickrichtung der Figur
    pub ry: Quat,
}
impl Frame<'_> {
    /// Von Figurachsen in die Welt
    #[inline]
    pub fn root(&self, v: Vec3) -> Vec3 {
        self.i.pos + self.ry * v
    }
    /// Knochen `c` in Ruhe, von Knochen `p` aus gesehen
    #[inline]
    pub fn off(&self, c: usize, p: usize) -> Vec3 {
        (self.rig.bind[c] - self.rig.bind[p]) * self.i.scale
    }
}
