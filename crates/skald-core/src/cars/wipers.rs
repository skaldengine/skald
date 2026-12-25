//! Scheibenwischer: Sie gehen an, wenn es regnet, und wischen schneller, je stärker er fällt. Was sie freiwischen, weiß
//! `World::wiper`.
use crate::{scene::quat_deg, world::World};
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_drive::{desc::WiperDesc, smooth};
use std::f32::consts::TAU;

/// Sekunden für einen Schwung hin und zurück, bei Niesel und im Wolkenbruch
const STROKE: [f32; 2] = [1.35, 0.8];
/// Längste Pause dazwischen
const PAUSE: f32 = 4.5;

#[derive(Clone, Debug, Default)]
pub struct Wipers {
    pub blades: Vec<u32>,
    /// 0 bis 1, so hat es das Skript verlangt. Ohne das entscheidet der Regen
    pub want: Option<f32>,
    /// Anteil des Schwungs, 0 = in Ruhe
    pub(super) phase: f32,
    /// Sekunden seit dem letzten Schwung
    pub(super) rest: f32,
}
impl Wipers {
    /// Wie eifrig sie wischen, 0 = gar nicht
    pub fn pace(&self, rain: f32) -> f32 {
        self.want.unwrap_or_else(|| smooth(0.02, 0.7, rain)).clamp(0.0, 1.0)
    }
    /// Ein angefangener Schwung geht immer zu Ende
    fn step(&mut self, much: f32, dt: f32) {
        self.rest += dt;
        if self.phase == 0.0 && (much < 0.01 || self.rest < PAUSE * (1.0 - much / 0.6)) {
            return;
        }
        self.phase += dt / (STROKE[0] + (STROKE[1] - STROKE[0]) * much);
        if self.phase >= 1.0 {
            self.phase = if much > 0.6 { self.phase.fract() } else { 0.0 };
            self.rest = 0.0;
        }
    }
    pub(super) fn show(&mut self, w: &mut World, all: &[WiperDesc], at: (Vec3, Quat), seen: bool, jumped: bool) {
        if self.blades.is_empty() {
            return;
        }
        self.step(self.pace(w.weather.now.rain), w.dt);
        let k = 0.5 - 0.5 * (self.phase * TAU).cos();
        self.put(w, all, at, |d| d.swing[0] + (d.swing[1] - d.swing[0]) * k);
        for b in &self.blades {
            if !jumped && w.get(*b).is_none_or(|e| e.visible == seen) {
                continue;
            }
            let Some(e) = w.get_mut(*b) else { continue };
            e.visible = seen;
            if jumped {
                e.prev = e.xform();
            }
        }
    }
    fn put(&self, w: &mut World, all: &[WiperDesc], (pos, rot): (Vec3, Quat), angle: impl Fn(&WiperDesc) -> f32) {
        for (b, d) in self.blades.iter().zip(all) {
            let turn = Quat::from_rotation_z(angle(d).to_radians());
            let to = (pos + rot * d.at, rot * quat_deg(d.rot) * turn);
            if w.get(*b).is_none_or(|e| (e.pos, e.rot) == to) {
                continue;
            }
            if let Some(e) = w.get_mut(*b) {
                (e.pos, e.rot) = to;
            }
        }
    }
    /// Einmal, sobald die Scheibe an ihrem Platz ist: Bei Winkel 0 erfährt sie, wo die Blätter liegen
    pub(super) fn fit(&self, w: &mut World, all: &[WiperDesc], pane: u32, at: (Vec3, Quat)) -> Result<()> {
        self.put(w, all, at, |_| 0.0);
        for (b, d) in self.blades.iter().zip(all) {
            w.wiper(*b, pane, d.reach, d.swing)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wipers_finish_their_stroke_and_rest() {
        let mut w = Wipers { blades: vec![1], ..Default::default() };
        let run = |w: &mut Wipers, much: f32, secs: f32| {
            (0..(secs * 60.0) as usize).filter(|_| (w.step(much, 1.0 / 60.0), w.phase > 0.0).1).count() as f32 / 60.0
        };
        assert_eq!(run(&mut w, 0.0, 3.0), 0.0);
        let (slow, fast) = (run(&mut w, 0.1, 20.0), run(&mut w, 1.0, 20.0));
        assert!(slow > 2.0 && slow < 12.0 && fast > 19.0, "{slow} {fast}");
        // Der Regen hört mitten im Schwung auf
        run(&mut w, 0.0, 2.0);
        assert_eq!(w.phase, 0.0);
    }
}
