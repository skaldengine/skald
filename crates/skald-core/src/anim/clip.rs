//! Eine Animation: Haltungen auf einer Zeitleiste, dazu Ereignisse. Gelesen wird sie in `clip_file`.
use super::{acts::Shape, beast::BeastPose, math::smooth, motion::BoneClip, pose::Pose};
use anyhow::Result;
use glam::Vec3;
use serde::Deserialize;
use skald_asset::motion::Spot;
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EventDesc {
    pub t: f32,
    pub name: String,
    #[serde(default)]
    pub value: f32,
}
/// Verlauf zwischen zwei Haltungen
#[derive(Clone, Copy, Debug)]
pub(super) enum Ease {
    Smooth,
    In,
    Out,
    Linear,
    Hold,
}
impl Ease {
    fn at(self, t: f32) -> f32 {
        match self {
            Ease::Smooth => smooth(t),
            Ease::In => t * t * t.sqrt(),
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t).sqrt(),
            Ease::Linear => t,
            Ease::Hold => (t >= 1.0) as u32 as f32,
        }
    }
}
#[derive(Clone, Debug)]
pub(super) struct Key {
    pub t: f32,
    pub ease: Ease,
    pub pose: Pose,
    pub mv: Vec3,
}
#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub looped: bool,
    pub upper: bool,
    pub len: f32,
    pub(super) keys: Vec<Key>,
    pub events: Vec<EventDesc>,
    /// Statt der Haltungen: ein Stück einer Aufnahme
    pub bones: Option<BoneClip>,
    /// Dieselbe Animation als Knochen, beim ersten Mal ausgerechnet
    pub(super) baked: OnceLock<BoneClip>,
    /// Was sie mit dem Körper macht, beim ersten Mal ausgerechnet
    pub(super) shape: OnceLock<Arc<Shape>>,
    /// Als Gangart eines Tiers: m/s bei Größe 1. `None`: Das verraten die Füße
    pub speed: Option<f32>,
    /// Tiere: Haltung zu jedem Schlüssel, bei Menschen leer
    pub(super) beast: Vec<BeastPose>,
}
/// Alle Animationen einer Datei
pub struct ClipSet(pub BTreeMap<String, Arc<Clip>>);

impl Clip {
    pub fn baked(self: &Arc<Self>) -> Result<BoneClip> {
        if let Some(b) = self.baked.get() {
            return Ok(b.clone());
        }
        let b = super::motion::bake(self)?;
        Ok(self.baked.get_or_init(|| b).clone())
    }
    /// Allein eine Aufnahme, ohne Schlüssel
    pub fn recorded(&self) -> bool {
        self.keys.is_empty() && self.bones.is_some()
    }
    /// Zwischen welchen Schlüsseln die Zeit `t` liegt, und wie weit
    fn between(&self, t: f32) -> (usize, usize, f32) {
        let k = &self.keys;
        if k.is_empty() {
            return Default::default(); // eine Aufnahme: Haltung und Weg stecken in `bones`
        }
        let t = if self.looped { t.rem_euclid(self.len.max(1e-3)) } else { t.clamp(0.0, self.len) };
        let i = k.iter().rposition(|k| k.t <= t).unwrap_or(0);
        if i + 1 >= k.len() {
            return (i, i, 0.0);
        }
        let (a, b) = (&k[i], &k[i + 1]);
        (i, i + 1, b.ease.at(((t - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0)))
    }
    /// Haltung und zurückgelegter Weg zur Zeit `t`
    pub fn sample(&self, t: f32) -> (Pose, Vec3) {
        let (i, n, u) = self.between(t);
        let (Some(a), Some(b)) = (self.keys.get(i), self.keys.get(n)) else { return Default::default() };
        if i == n { (a.pose, a.mv) } else { (a.pose.lerp(&b.pose, u), a.mv.lerp(b.mv, u)) }
    }
    /// Haltung eines Tiers zur Zeit `t`
    pub fn sample_beast(&self, t: f32) -> BeastPose {
        let (i, n, u) = self.between(t);
        match (self.beast.get(i), self.beast.get(n)) {
            (Some(a), Some(b)) => a.lerp(b, u),
            _ => BeastPose::default(),
        }
    }
    /// Weg und Drehung von `a` bis `b`, gesehen von der Stelle zur Zeit `a`
    pub fn travel(&self, a: f32, b: f32) -> Spot {
        match &self.bones {
            Some(c) => c.travel(a.clamp(0.0, self.len), b.clamp(0.0, self.len)),
            None => Spot { pos: self.sample(b).1 - self.sample(a).1, yaw: 0.0 },
        }
    }
    /// Für Körper ohne Animationsdatei
    pub fn empty() -> Self {
        Self {
            name: String::new(),
            looped: true,
            upper: false,
            len: 1.0,
            keys: vec![Key { t: 0.0, ease: Ease::Smooth, pose: Pose::default(), mv: Vec3::ZERO }],
            events: vec![],
            bones: None,
            baked: OnceLock::new(),
            shape: OnceLock::new(),
            speed: None,
            beast: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eine_aufnahme_hat_keine_schluessel() {
        let c = Clip { keys: vec![], ..Clip::empty() };
        assert_eq!(c.sample(0.4).1, Vec3::ZERO);
        c.sample_beast(0.4);
    }
}
