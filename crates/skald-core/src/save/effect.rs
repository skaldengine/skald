//! Der Effekt, den ein Ding aus seiner Beschreibung mitbringt: zu Ende, gebremst oder umgefärbt. Was ein Skript selbst
//! beginnt, gehört ihm und steht nicht im Spielstand.
use crate::{
    fx::Source,
    world::{AudioCmd, World},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use skald_render::Shade;

const KEY: &str = "effect";

#[derive(PartialEq, Serialize, Deserialize)]
struct Now {
    rate: f32,
    color: [f32; 4],
    values: Shade,
}
impl World {
    /// Seine Quelle, solange sie läuft
    pub(crate) fn own_effect(&self, id: u32) -> Option<&Source> {
        let name = &self.get(id)?.effect.as_ref()?.name;
        self.fx.sources.iter().find(|s| s.follow == Some(id) && s.name == *name)
    }
    /// `false`: angehalten oder von selbst zu Ende, sonst seine Werte, wenn ein Skript sie geändert hat
    pub(super) fn note_effect(&self, id: u32, m: &mut Map<String, Value>) {
        let Some(d) = self.get(id).and_then(|e| e.effect.as_ref()) else { return };
        let Some(s) = self.own_effect(id) else {
            m.insert(KEY.into(), json!(false));
            return;
        };
        let now = Now { rate: s.rate, color: s.tint, values: s.values.clone() };
        if now != (Now { rate: d.rate, color: d.color, values: d.values.clone() }) {
            m.insert(KEY.into(), json!(now));
        }
    }
    /// Beim Aufbau der Szene hat er begonnen. Was vorbei war, ist auch nicht zu hören
    pub(super) fn resume_effect(&mut self, id: u32, m: &Map<String, Value>) {
        let (Some(v), Some(s)) = (m.get(KEY), self.own_effect(id)) else { return };
        if *v == json!(false) {
            let (at, source, sound) = (s.pos, s.id, s.effect.sound.as_ref().map(|n| n.name.clone()));
            let its = |c: &AudioCmd| match c {
                AudioCmd::Play { name, how } => Some(name) == sound.as_ref() && how.pos == Some(at),
                _ => false,
            };
            self.audio.retain(|c| !its(c));
            self.fx.stop(source);
        } else if let Ok(n) = Now::deserialize(v) {
            let source = s.id;
            self.effect_rate(source, n.rate);
            self.effect_color(source, n.color);
            if let Err(e) = self.effect_shade(source, &n.values) {
                log::warn!("save: {e:#}");
            }
        }
    }
}
