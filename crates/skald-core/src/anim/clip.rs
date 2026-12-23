//! Eine Animation: Haltungen auf einer Zeitleiste, dazu Ereignisse. Gelesen wird sie in `clip_file`.
use super::{beast::BeastPose, math::smooth, pose::Pose};
use glam::Vec3;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::Arc};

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
    /// Tiere: Haltung zu jedem Schlüssel, bei Menschen leer
    pub(super) beast: Vec<BeastPose>,
}
/// Alle Animationen einer Datei
pub struct ClipSet(pub BTreeMap<String, Arc<Clip>>);

impl Clip {
    /// Zwischen welchen Schlüsseln die Zeit `t` liegt, und wie weit
    fn between(&self, t: f32) -> (usize, usize, f32) {
        let k = &self.keys;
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
        let (a, b) = (&self.keys[i], &self.keys[n]);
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
    /// Für Körper ohne Animationsdatei
    pub fn empty() -> Self {
        Self {
            name: String::new(),
            looped: true,
            upper: false,
            len: 1.0,
            keys: vec![Key { t: 0.0, ease: Ease::Smooth, pose: Pose::default(), mv: Vec3::ZERO }],
            events: vec![],
            beast: vec![],
        }
    }
}
