//! Felder von `glass`, `veil` und `decal`: Glas, Schleier und Aufkleber. Erklärt in `docs/en/transparency.md`.
use crate::inspector::hints::Hint::{self, *};
use serde_json::Value;
use skald_render::{DecalDesc, GlassDesc, VeilDesc};

type Row = (&'static str, &'static str, Hint);
const GLASS: &[Row] = &[
    ("color", "What is left of white light", Color),
    ("depth", "After this much of it", Log(0.001, 20.0, " m")),
    ("ior", "Refractive index", Range(1.0, 3.0, "")),
    ("thin", "Thickness of a pane", Log(0.0, 0.1, " m")),
    ("rough", "Frosted", Range(0.0, 1.0, "")),
    ("dispersion", "Splits light into colours", Range(0.0, 0.1, "")),
    ("haze", "Milky inside", Range(0.0, 1.0, "")),
    ("haze_color", "Colour of the haze", Color),
    ("dirt", "Dust and fingerprints", Range(0.0, 1.0, "")),
    ("scratches", "Scratches", Range(0.0, 1.0, "")),
    ("flaws", "Cracks and bubbles inside", Range(0.0, 1.0, "")),
    ("flaw_size", "Size of the cracks", Log(0.005, 5.0, " m")),
    ("wavy", "Uneven surface", Range(0.0, 0.5, "")),
    ("wave_size", "Size of the waves", Log(0.01, 5.0, " m")),
    ("bounces", "Surfaces a look follows", Range(1.0, 16.0, "")),
];
const VEIL: &[Row] = &[
    ("opacity", "Seen straight on", Range(0.0, 1.0, "")),
    ("rim", "Added at the edges", Range(0.0, 1.0, "")),
    ("rim_power", "How narrow the edges are", Range(0.5, 10.0, "")),
    ("add", "Only adds light", Auto),
    ("soft", "Fades before solid things", Log(0.0, 5.0, " m")),
    ("edge", "Glows where it touches", Range(0.0, 20.0, "")),
    ("distort", "Bends the picture behind", Range(0.0, 0.2, "")),
    ("ragged", "Torn", Range(0.0, 1.0, "")),
    ("fade", "Fades out towards a circle", Range(0.0, 1.0, "")),
    ("scale", "Size of the pattern", Log(0.01, 20.0, " m")),
    ("flow", "The pattern drifts", Step(0.01, " m/s")),
    ("pattern", "Pattern", Choice(&["smoke", "cells", "bands"])),
];
const DECAL: &[Row] = &[
    ("color", "Replaces the colour", Range(0.0, 1.0, "")),
    ("normal", "Replaces the relief", Range(0.0, 1.0, "")),
    ("rough", "Replaces the roughness", Range(0.0, 1.0, "")),
    ("metal", "Replaces the metal", Range(0.0, 1.0, "")),
    ("wet", "Wet", Range(0.0, 1.0, "")),
    ("edge", "Fades out towards a circle", Range(0.0, 1.0, "")),
    ("ragged", "Frayed border", Range(0.0, 1.0, "")),
    ("angle", "Sticks up to this slope", Range(0.0, 90.0, "°")),
    ("cells", "Shapes in the texture", Step(0.05, "")),
];

/// Schlüssel der Tabelle, Abschnitt, Felder, Vorgaben
pub fn tables() -> [(&'static str, &'static str, &'static [Row], Value); 3] {
    [
        ("glass", "Glass and liquids", GLASS, super::fields::plain(GlassDesc::default())),
        ("veil", "Veil: ghosts, smoke, shields", VEIL, super::fields::plain(VeilDesc::default())),
        ("decal", "Decal", DECAL, super::fields::plain(DecalDesc::default())),
    ]
}
