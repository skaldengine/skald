//! Was eine Figur will und was sie darf.
use super::ctx::level;
use glam::Vec3;

/// Was die Figur in diesem Bild will. Ein Skript sagt es in jedem Bild neu.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    /// Stick: rechts und hoch
    pub x: f32,
    pub y: f32,
    /// Blick der Kamera
    pub view: Vec3,
    /// Taste in diesem Bild gedrückt: springen, loslassen
    pub jump: bool,
    pub drop: bool,
    /// Taste gehalten: schneller, auftauchen, tiefer tauchen
    pub fast: bool,
    pub rise: bool,
    pub sink: bool,
}
impl Ask {
    /// Rechts der Kamera, waagrecht
    pub fn right(&self) -> Vec3 {
        level(self.view).cross(Vec3::Y).normalize_or(Vec3::X)
    }
    /// Gewünschte Richtung am Boden, 0..1 lang
    pub fn way(&self) -> Vec3 {
        (level(self.view).normalize_or(Vec3::NEG_Z) * self.y + self.right() * self.x).clamp_length_max(1.0)
    }
    /// Stick zur Seite, auf das Rechts einer Wand umgerechnet: Von der anderen Seite gesehen ist es umgekehrt.
    pub fn side(&self, right: Vec3) -> f32 {
        let turn = if self.right().dot(right) < -0.25 { -1.0 } else { 1.0 };
        if self.x.abs() < 0.15 { 0.0 } else { self.x * turn }
    }
    /// Zeigt der Stick weg von einer Wand?
    pub fn away(&self, n: Vec3) -> bool {
        self.way().dot(n) > 0.6
    }
}

/// Woran freies Klettern Halt findet
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Free {
    /// Nur an Dingen mit `climb = true`
    #[default]
    Marked,
    /// Auch am Gelände
    Soil,
    None,
}
#[derive(Clone, Copy, Debug)]
pub struct Opts {
    pub free: Free,
    /// Läuft von selbst über Hindernisse, an Leitern und in Spalten
    pub auto: bool,
    pub swim: bool,
    /// Greift im Sprung nach Kanten und Seilen
    pub grab: bool,
    /// m/s nach oben beim Springen
    pub jump: f32,
}
impl Default for Opts {
    fn default() -> Self {
        Self { free: Free::Marked, auto: true, swim: true, grab: true, jump: 6.2 }
    }
}
