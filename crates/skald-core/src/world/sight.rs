//! Scharfstellen auf ein Ding: Die Schärfeebene folgt ihm und wandert weich von dort, wo sie war.
use super::World;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_render::Camera;

/// Worauf die Kamera scharf stellt
#[derive(Clone)]
pub struct Sight {
    who: u32,
    /// Leer = Mitte des Dings
    bone: String,
    /// Entfernung, aus der die Schärfe kommt, und wie weit sie ist
    from: f32,
    done: f32,
    secs: f32,
}

impl World {
    /// `who`: Ding, `bone`: Knochen daran oder leer
    pub fn focus_on(&mut self, who: u32, bone: &str, secs: f32) -> Result<()> {
        let e = self.get(who).context("the thing to focus on no longer exists")?;
        if !bone.is_empty() {
            let c = e.char.as_ref().with_context(|| format!("'{}' is not a character and has no bones", e.name))?;
            ensure!(c.anim.bone_pos(bone).is_some(), "'{}' has no bone '{bone}'", e.name);
        }
        let from = self.focus();
        let done = if secs > 0.0 { 0.0 } else { 1.0 };
        self.sight = Some(Sight { who, bone: bone.into(), from, done, secs: secs.max(1e-3) });
        Ok(())
    }
    /// Dasselbe mit "name" oder "name:knochen"
    pub fn focus_on_name(&mut self, n: &str, secs: f32) -> Result<()> {
        let (name, bone) = n.split_once(':').unwrap_or((n, ""));
        let id = self.find(name).with_context(|| format!("there is nothing called '{name}' to focus on"))?;
        self.focus_on(id, bone, secs)
    }
    pub(crate) fn step_sight(&mut self, dt: f32) {
        if let Some(s) = &mut self.sight {
            s.done = (s.done + dt / s.secs).min(1.0);
            // Fortgenommenes hält die Schärfe, wo sie war
            let (id, far) = (s.who, self.focus());
            if self.get(id).is_none() {
                self.cam.focus = far;
                self.sight = None;
            }
        }
    }
    /// Entfernung der Schärfeebene
    pub fn focus(&self) -> f32 {
        let Some(s) = &self.sight else { return self.cam.focus };
        let Some(to) = self.target(s).map(|p| depth(&self.cam, p)) else { return s.from };
        let k = s.done * s.done * (3.0 - 2.0 * s.done);
        // Im Kehrwert: So wandert die Schärfe gleichmäßig durchs Bild
        1.0 / (1.0 / s.from.max(0.1) * (1.0 - k) + 1.0 / to.max(0.1) * k)
    }
    fn target(&self, s: &Sight) -> Option<Vec3> {
        let e = self.get(s.who)?;
        let bone = |n: &str| e.char.as_ref().and_then(|c| c.anim.bone_pos(n));
        Some(match s.bone.as_str() {
            "" => bone("head").unwrap_or(e.pos),
            b => bone(b).unwrap_or(e.pos),
        })
    }
}
/// Abstand entlang der Blickrichtung
fn depth(c: &Camera, p: Vec3) -> f32 {
    (p - c.pos).dot((c.target - c.pos).normalize_or(Vec3::NEG_Z))
}
