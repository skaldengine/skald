//! Die zuletzt gemischte Stimmung. Wer in einer Höhle steht, mischt sonst jedes Bild dasselbe über den Text beider
//! Stimmungen, und jede Frage eines Skripts nach `world:env_here` noch einmal.
use serde_json::Value;
use skald_render::Env;
use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

/// Gehört zu den Dateien aus `moods/`, die eine Welt gerade hat. Eine Kopie der Welt fängt leer an
#[derive(Default)]
pub(super) struct Mixed(Mutex<Option<Box<Last>>>);
struct Last {
    base: Env,
    on: Vec<(String, f32)>,
    pins: BTreeMap<String, Value>,
    env: Env,
}
impl Clone for Mixed {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl Mixed {
    /// Was `mix` aus genau diesen Zutaten macht, neu gerechnet nur, wenn sich eine geändert hat
    pub fn get(
        &self,
        base: &Env,
        on: &[(&str, f32)],
        pins: &BTreeMap<String, Value>,
        mix: impl FnOnce() -> Env,
    ) -> Env {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(l) = &*last
            && l.on.iter().map(|m| (m.0.as_str(), m.1)).eq(on.iter().copied())
            && l.base == *base
            && l.pins == *pins
        {
            return l.env.clone();
        }
        let env = mix();
        let on = on.iter().map(|m| (m.0.to_string(), m.1)).collect();
        *last = Some(Box::new(Last { base: base.clone(), on, pins: pins.clone(), env: env.clone() }));
        env
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_again_only_when_something_changed() {
        let (m, mut base, mut pins) = (Mixed::default(), Env::default(), BTreeMap::new());
        let count = std::cell::Cell::new(0);
        let ask = |base: &Env, k: f32, pins: &_| {
            let mix = || {
                count.set(count.get() + 1);
                Env { fog: base.fog + k, ..base.clone() }
            };
            assert_eq!(m.get(base, &[("cave", k)], pins, mix).fog, base.fog + k);
            count.get()
        };
        assert_eq!((ask(&base, 0.5, &pins), ask(&base, 0.5, &pins)), (1, 1));
        assert_eq!(ask(&base, 0.75, &pins), 2);
        base.wind = 3.0;
        assert_eq!((ask(&base, 0.75, &pins), ask(&base, 0.75, &pins)), (3, 3));
        pins.insert("fog".into(), Value::from(1.0));
        assert_eq!((ask(&base, 0.75, &pins), ask(&base, 0.75, &pins)), (4, 4));
    }
}
