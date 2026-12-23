//! Eine Linie durch die Landschaft: alle halben Meter ein Punkt mit Richtung, Breite, Neigung und Krümmung. Straßen,
//! Flüsse und Zäune sind solche Linien, Fahrzeuge und Gegner fahren an ihnen entlang.
mod build;
mod find;
mod seek;
#[cfg(test)]
mod tests;

pub(crate) use build::{blur, curve};
pub(crate) use seek::Seek;

use glam::{Vec2, Vec3, Vec3Swizzles};

/// Abstand der Punkte in Metern, etwa
pub const STEP: f32 = 0.5;

/// Eine Stelle auf der Linie
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// Mitte der Fläche
    pub pos: Vec3,
    /// Fahrtrichtung, mit Steigung
    pub dir: Vec3,
    /// Nach rechts, mit Neigung
    pub right: Vec3,
    pub up: Vec3,
    pub width: f32,
    /// Neigung in Grad, positiv = rechte Seite tiefer
    pub bank: f32,
    /// 1 / Radius der Kurve in der Ebene, positiv = nach rechts
    pub curve: f32,
    /// Steigung als Anteil: 0.1 = 10 %
    pub grade: f32,
}
/// Antwort auf „wo auf der Linie bin ich?“
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Near {
    /// Meter vom Anfang
    pub s: f32,
    /// Meter rechts der Mitte, in der Ebene
    pub side: f32,
    /// Abstand in der Ebene. Vor dem Anfang und hinter dem Ende größer als `side`
    pub away: f32,
}
#[derive(Clone, Copy, Debug)]
struct Point {
    pos: Vec3,
    width: f32,
    bank: f32,
    curve: f32,
}
/// 32 Punkte und der Kreis, in dem sie liegen
#[derive(Clone, Copy, Debug)]
struct Block {
    mid: Vec2,
    r: f32,
    /// Breiteste Stelle darin
    width: f32,
}
#[derive(Clone, Debug)]
pub struct Way {
    points: Vec<Point>,
    blocks: Vec<Block>,
    groups: Vec<Block>,
    step: f32,
    closed: bool,
}

impl Way {
    /// Länge in der Ebene
    pub fn length(&self) -> f32 {
        (self.points.len() - 1) as f32 * self.step
    }
    pub fn closed(&self) -> bool {
        self.closed
    }
    pub fn widest(&self) -> f32 {
        self.blocks.iter().map(|b| b.width).fold(0.0, f32::max)
    }
    /// Genauer Abstand der Punkte
    pub fn step(&self) -> f32 {
        self.step
    }
    /// Alle Punkte der Reihe nach. Bei einem Rundkurs ist der letzte der erste
    pub fn points(&self) -> impl Iterator<Item = Spot> + '_ {
        (0..self.points.len()).map(|i| self.at(i as f32 * self.step))
    }
    /// `s` außerhalb: bei einem Rundkurs weiter im Kreis, sonst das Ende
    pub fn wrap(&self, s: f32) -> f32 {
        if self.closed { s.rem_euclid(self.length()) } else { s.clamp(0.0, self.length()) }
    }
    /// Weg von `a` nach `b` in Fahrtrichtung. Auf einem Rundkurs der kürzere, rückwärts negativ
    pub fn ahead(&self, a: f32, b: f32) -> f32 {
        let l = self.length();
        if self.closed { (b - a + l * 0.5).rem_euclid(l) - l * 0.5 } else { b - a }
    }
    fn part(&self, s: f32) -> (usize, f32) {
        let t = self.wrap(s) / self.step;
        let i = (t as usize).min(self.points.len() - 2);
        (i, t - i as f32)
    }
    pub fn at(&self, s: f32) -> Spot {
        let (i, t) = self.part(s);
        let n = self.points.len();
        // Richtung an den Punkten, dazwischen gemischt: So knickt nichts
        let dir = |i: usize| {
            let (a, b) = if self.closed {
                (if i == 0 { n - 2 } else { i - 1 }, if i == n - 1 { 1 } else { i + 1 })
            } else {
                (i.saturating_sub(1), (i + 1).min(n - 1))
            };
            (self.points[b].pos - self.points[a].pos).normalize_or(Vec3::NEG_Z)
        };
        let (a, b) = (self.points[i], self.points[i + 1]);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let d = dir(i).lerp(dir(i + 1), t).normalize_or(Vec3::NEG_Z);
        let bank = mix(a.bank, b.bank);
        let flat = d.cross(Vec3::Y).normalize_or(Vec3::X);
        let (sin, cos) = bank.to_radians().sin_cos();
        let right = flat * cos - flat.cross(d) * sin;
        let level = d.xz().length().max(1e-4);
        Spot {
            pos: a.pos.lerp(b.pos, t),
            dir: d,
            right,
            up: right.cross(d),
            width: mix(a.width, b.width),
            bank,
            curve: mix(a.curve, b.curve),
            grade: d.y / level,
        }
    }
}
