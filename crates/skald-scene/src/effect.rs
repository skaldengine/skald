//! `effect` an einem Ding: ein Effekt aus `effects/`, der mit ihm wandert.
use super::quat_deg;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Nur der Name, oder eine Tabelle mit Ort und Stärke
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum EffectRef {
    Name(String),
    Full(EffectAt),
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct EffectAt {
    pub name: String,
    /// Relativ zum Ding, wie `rot` in Grad
    pub pos: Vec3,
    pub rot: [f32; 3],
    pub scale: f32,
    /// Faktor für die Zahl der Teilchen, 0 = Pause
    pub rate: f32,
    pub color: [f32; 4],
    /// Werte für die Shader des Spiels an seinen Teilchen
    pub values: skald_render::Shade,
    /// Faktor für sein Licht
    pub light: f32,
}
impl Default for EffectAt {
    fn default() -> Self {
        Self {
            name: String::new(),
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            scale: 1.0,
            rate: 1.0,
            color: [1.0; 4],
            values: Default::default(),
            light: 1.0,
        }
    }
}
impl EffectRef {
    pub fn at(&self) -> EffectAt {
        match self {
            Self::Name(n) => EffectAt { name: n.clone(), ..Default::default() },
            Self::Full(e) => e.clone(),
        }
    }
}
impl EffectAt {
    pub fn quat(&self) -> Quat {
        quat_deg(self.rot)
    }
}
