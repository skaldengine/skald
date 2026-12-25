//! Aussehen der Schlüssel von `effect` an einem Ding und von Feuern, siehe `docs/en/effects.md`.
use super::Hint::{self, *};
use crate::asset::AssetKind;

pub const EFFECT: &[(&str, &str, &str, Hint)] = &[
    ("entity", "effect", "Effect", Auto),
    ("effect", "name", "Effect", Asset(AssetKind::Effect)),
    ("effect", "pos", "Effect", Step(0.01, " m")),
    ("effect", "rot", "Effect", Step(0.5, "°")),
    ("effect", "scale", "Effect", Log(0.05, 20.0, "×")),
    ("effect", "rate", "Effect", Range(0.0, 4.0, "×")),
    ("effect", "color", "Effect", Tint),
    ("effect", "values", "Effect", Sparks),
    ("effect", "light", "Effect", Range(0.0, 4.0, "×")),
    ("fire", "pos", "Fire", Step(0.01, " m")),
    ("fire", "scale", "Fire", Log(0.05, 20.0, "×")),
    ("fire", "volume", "Fire", Auto),
    ("fire", "wide", "Fire", Log(0.1, 10.0, "×")),
    ("fire", "tall", "Fire", Log(0.1, 10.0, "×")),
    ("fire", "taper", "Fire", Range(0.0, 1.0, "")),
    ("fire", "lean", "Fire", Step(0.05, "")),
    ("fire", "bright", "Fire", Range(0.0, 2.0, "")),
    ("fire", "tint", "Fire", Color),
    ("fire", "power", "Fire", Log(0.0, 200.0, "")),
    ("fire", "color", "Fire", Color),
    ("fire", "light_at", "Fire", Step(0.01, " m")),
    ("fire", "range", "Fire", Log(0.5, 200.0, " m")),
    ("fire", "fog", "Fire", Range(0.0, 4.0, "×")),
    ("fire", "channels", "Fire", Channels),
];
