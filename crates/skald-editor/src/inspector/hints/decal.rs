//! Aussehen der Schlüssel von `[[decal]]`, siehe `docs/en/transparency.md`.
use super::Hint::{self, *};
use crate::asset::AssetKind;

pub const DECAL: &[(&str, &str, &str, Hint)] = &[
    ("decal", "material", "Decal", Asset(AssetKind::Material)),
    ("decal", "pos", "Decal", Step(0.01, " m")),
    ("decal", "dir", "Decal", Step(0.01, "")),
    ("decal", "spin", "Decal", Range(-180.0, 180.0, "°")),
    ("decal", "size", "Decal", Step(0.01, " m")),
    ("decal", "cell", "Decal", Step(0.05, "")),
    ("decal", "alpha", "Decal", Range(0.0, 1.0, "")),
    ("decal", "tint", "Decal", Color),
    ("decal", "glow", "Decal", Range(0.0, 20.0, "×")),
    ("decal", "life", "Time", Range(0.0, 120.0, " s")),
    ("decal", "fade", "Time", Range(0.0, 20.0, " s")),
    ("decal", "fade_in", "Time", Range(0.0, 20.0, " s")),
];
