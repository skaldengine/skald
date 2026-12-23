//! Aufnahme, wie sie aus der Datei kommt: Gelenke mit fremden Namen, je Bild Drehung und Ort in der Welt.
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};

pub type Place = (Quat, Vec3);

#[derive(Clone, Default)]
pub struct Source {
    pub names: Vec<String>,
    /// Eltern stehen vor ihren Kindern
    pub parent: Vec<i32>,
    pub rate: f32,
    /// Haltung ohne Bewegung: bei glTF die Bindung, bei BVH alle Drehungen null
    pub rest: Vec<Place>,
    pub frames: Vec<Vec<Place>>,
}
/// Längste Aufnahme in Sekunden
pub const LONGEST: f32 = 3600.0;

impl Source {
    pub fn check(&self) -> Result<()> {
        ensure!(self.frames.len() > 1, "contains no movement (fewer than two frames)");
        ensure!((1.0..=1000.0).contains(&self.rate), "{} frames per second cannot be right", self.rate);
        ensure!(self.len() <= LONGEST, "it lasts {:.0} s, more than {LONGEST} s are not possible", self.len());
        let good = |p: &Place| p.0.is_finite() && p.1.is_finite();
        ensure!(self.frames.iter().flatten().all(good), "contains invalid numbers");
        Ok(())
    }
    /// Dieselbe Aufnahme mit den Gelenken von `o`, für Dateien, die sich nur in Nebengelenken unterscheiden
    pub fn like(mut self, o: &Source, needed: impl Iterator<Item = usize>) -> Result<Self> {
        let at: Vec<Option<usize>> = o.names.iter().map(|n| self.names.iter().position(|x| x == n)).collect();
        for k in needed {
            ensure!(at[k].is_some(), "has no bone '{}'", o.names[k]);
        }
        let pick = |f: &Vec<Place>| at.iter().map(|i| i.map_or((Quat::IDENTITY, Vec3::ZERO), |i| f[i])).collect();
        self.rest = pick(&self.rest);
        self.frames = self.frames.iter().map(pick).collect();
        (self.names, self.parent) = (o.names.clone(), o.parent.clone());
        Ok(self)
    }
    /// Lage aller Gelenke zur Zeit `t`
    pub fn at(&self, t: f32, out: &mut Vec<Place>) {
        let x = (t * self.rate).clamp(0.0, (self.frames.len() - 1) as f32);
        let i = (x as usize).min(self.frames.len() - 2);
        let u = x - i as f32;
        let (a, b) = (&self.frames[i], &self.frames[i + 1]);
        out.clear();
        out.extend(a.iter().zip(b).map(|(a, b)| (a.0.slerp(b.0, u), a.1.lerp(b.1, u))));
    }
    pub fn len(&self) -> f32 {
        (self.frames.len() - 1) as f32 / self.rate
    }
    /// Gelenk nach Namen, Fehler nennen alle
    pub fn find(&self, n: &str) -> Result<usize> {
        let i = self.names.iter().position(|x| x == n);
        i.ok_or_else(|| anyhow::anyhow!("the bone '{n}' is missing. Available: {}", self.names.join(", ")))
    }
}
