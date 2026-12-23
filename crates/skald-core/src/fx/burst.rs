//! `fx:burst` und `fx:emitter`: Teilchen, deren Werte das Skript selbst nennt. Aussehen und Verhalten am Boden kommen
//! aus dem gleichnamigen Effekt.
use super::{Fx, Source};
use crate::effects::{EffectDesc, EmitterDesc, Library};
use anyhow::{Context, Result};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Ein Stoß Partikel oder, mit `rate`, eine dauerhafte Quelle.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FxDesc {
    /// "staub", "glut", "brocken", "funke", "flamme", "gischt" oder ein anderer Effekt
    pub kind: String,
    pub pos: Vec3,
    pub count: u32,
    /// Teilchen je Sekunde (nur bei fx.emitter)
    pub rate: f32,
    /// Halbe Kanten des Startbereichs
    pub area: Vec3,
    pub vel: Vec3,
    /// Zufällige Geschwindigkeit in alle Richtungen
    pub spread: f32,
    pub size: f32,
    /// Größe am Ende im Verhältnis zum Anfang
    pub grow: f32,
    pub life: f32,
    pub gravity: f32,
    pub drag: f32,
    #[serde(deserialize_with = "super::hue::rgba")]
    pub color: [f32; 4],
    /// Wie stark der Wind mitnimmt
    pub wind: f32,
}
impl Default for FxDesc {
    fn default() -> Self {
        Self {
            kind: "staub".into(),
            pos: Vec3::ZERO,
            count: 10,
            rate: 0.0,
            area: Vec3::ZERO,
            vel: Vec3::Y,
            spread: 0.5,
            size: 0.05,
            grow: 1.0,
            life: 1.0,
            gravity: 0.0,
            drag: 1.0,
            color: [1.0; 4],
            wind: 0.0,
        }
    }
}
impl FxDesc {
    /// Die Art mit den Werten des Skripts. Die Farbe kommt mit dem Stoß, sonst wäre jede eine eigene Art
    fn emitter(&self, l: &Library) -> Result<(EmitterDesc, f32)> {
        let e = l.get(&self.kind)?;
        let base = e.emitter.first().with_context(|| format!("effect '{}' has no [[emitter]]", self.kind))?;
        let one = self.grow == 1.0 || !self.grow.is_finite();
        // Rauch bläht sich erst schnell auf, dann langsam
        let grow = |q: f32| [q, 1.0 + (self.grow - 1.0) * q.sqrt()];
        let d = EmitterDesc {
            area: self.area,
            vel: self.vel,
            spread: self.spread,
            life: [self.life * 0.6, self.life * 1.3].map(|v| v.max(0.01)),
            size: [self.size * 0.55, self.size * 1.4].map(|v| v.max(1e-4)),
            grow: if one { vec![] } else { [0.0, 0.07, 0.2, 0.4, 0.7, 1.0].map(grow).to_vec() },
            gravity: self.gravity,
            drag: self.drag,
            wind: self.wind,
            color: [1.0; 4],
            ..base.clone()
        };
        Ok((d, e.range))
    }
}

impl Fx {
    pub fn burst(&mut self, l: &Library, d: &FxDesc, n: u32) -> Result<()> {
        let (e, range) = d.emitter(l)?;
        let Some(late) = self.begin(&d.kind, 0, d.pos) else { return Ok(()) };
        self.release(l, &e, range.max(400.0), (n, late, None), |b| {
            b.pos = d.pos.into();
            b.tint = d.color;
        })
    }
    pub fn emitter(&mut self, l: &Library, id: u32, d: &FxDesc, follow: Option<u32>) -> Result<()> {
        let (mut e, range) = d.emitter(l)?;
        (e.rate, e.burst) = (1.0, 0);
        let effect = EffectDesc { range: range.max(400.0), emitter: vec![e], ..Default::default() };
        let mut s = Source::new(id, Arc::new(effect), d.pos);
        (s.rate, s.tint, s.follow) = (d.rate, d.color, follow);
        self.sources.push(s);
        Ok(())
    }
}
