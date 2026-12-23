//! Aussehen der Schlüssel von `effect` an einem Ding, siehe `docs/en/effects.md`.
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
];
