//! Wie ein Schlüssel im Inspektor aussieht: Bereich, Einheit, Farbe, Auswahl. Was hier fehlt, richtet sich nach der Vorgabe.
use crate::asset::AssetKind;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hint {
    /// Aus dem Typ der Vorgabe schließen
    Auto,
    /// Regler von, bis, Einheit. Eingetippt gehen auch andere Werte
    Range(f32, f32, &'static str),
    /// Wie `Range`, unten feiner als oben
    Log(f32, f32, &'static str),
    /// Zahl oder mehrere, Schritt je Pixel, Einheit
    Step(f32, &'static str),
    Color,
    /// Farbe und dahinter ihre Stärke
    Tint,
    Asset(AssetKind),
    Assets(AssetKind),
    Choice(&'static [&'static str]),
    /// Nur zeigen, wenn es im Text steht
    Rare,
}
use Hint::*;

/// Art, Weg, Abschnitt, Aussehen. Die Reihenfolge ist die im Inspektor
pub const HINTS: &[(&str, &str, &str, Hint)] = &[
    ("entity", "pos", "Transform", Step(0.01, " m")),
    ("entity", "rot", "Transform", Step(0.5, "°")),
    ("entity", "scale", "Transform", Step(0.005, "×")),
    ("entity", "ground", "Transform", Auto),
    ("entity", "model", "Look", Asset(AssetKind::Model)),
    ("entity", "character", "Look", Asset(AssetKind::Character)),
    ("entity", "paint", "Look", Auto),
    ("entity", "tint", "Look", Tint),
    ("entity", "glow", "Look", Range(0.0, 20.0, "×")),
    ("entity", "snow", "Look", Range(-1.0, 1.0, "")),
    ("entity", "dirt", "Look", Range(0.0, 1.0, "")),
    ("entity", "dirt_color", "Look", Color),
    ("entity", "visible", "Look", Auto),
    ("entity", "wind", "Look", Auto),
    ("entity", "rt", "Look", Auto),
    ("entity", "far", "Look", Step(1.0, " m")),
    ("entity", "collider.shape", "Collider", Choice(&["box", "sphere", "capsule", "cylinder", "mesh", "none"])),
    ("entity", "collider.size", "Collider", Step(0.01, " m")),
    ("entity", "collider.offset", "Collider", Step(0.01, " m")),
    ("entity", "mass", "Collider", Step(0.5, " kg")),
    ("entity", "name", "Script", Auto),
    ("entity", "group", "Script", Auto),
    ("entity", "tags", "Script", Auto),
    ("place", "columns", "Rows", Auto),
    ("place", "rows", "Rows", Rare),
    ("prefab", "prefab", "Prefab", Asset(AssetKind::Prefab)),
    ("prefab", "pos", "Transform", Step(0.01, " m")),
    ("prefab", "rot", "Transform", Step(0.5, "°")),
    ("prefab", "scale", "Transform", Step(0.005, "×")),
    ("prefab", "ground", "Transform", Auto),
    ("light", "pos", "Light", Step(0.01, " m")),
    ("light", "color", "Light", Color),
    ("light", "power", "Light", Log(0.0, 1000.0, "")),
    ("light", "range", "Light", Log(0.0, 200.0, " m")),
    ("light", "radius", "Light", Log(0.0, 5.0, " m")),
    ("light", "flicker", "Light", Range(0.0, 1.0, "")),
    ("fire", "pos", "Fire", Step(0.01, " m")),
    ("fire", "scale", "Fire", Log(0.05, 20.0, "×")),
    ("fire", "power", "Fire", Log(0.0, 200.0, "")),
    ("fire", "tint", "Fire", Color),
    ("mist", "pos", "Mist", Step(0.01, " m")),
    ("mist", "size", "Mist", Step(0.05, " m")),
    ("mist", "density", "Mist", Log(0.0, 2.0, "")),
    ("mist", "rise", "Mist", Range(-2.0, 4.0, " m/s")),
    ("water", "path", "Water", Auto),
    ("water", "pos", "Water", Step(0.01, " m")),
    ("water", "size", "Water", Step(0.1, " m")),
    ("water", "color", "Water", Color),
    ("water", "flow", "Water", Range(0.0, 8.0, " m/s")),
    ("water", "waves", "Water", Range(0.0, 2.0, "")),
    ("water", "clear", "Water", Log(0.0, 40.0, " m")),
    ("water", "foam", "Water", Range(0.0, 3.0, "")),
    ("scatter", "models", "What", Assets(AssetKind::Model)),
    ("scatter", "count", "What", Step(1.0, "")),
    ("scatter", "seed", "What", Step(0.1, "")),
    ("scatter", "center", "Where", Step(0.05, " m")),
    ("scatter", "radius", "Where", Step(0.05, " m")),
    ("scatter", "on", "Where", Auto),
    ("scatter", "max_slope", "Where", Range(0.0, 90.0, "°")),
    ("scatter", "height", "Where", Step(0.1, " m")),
    ("scatter", "along", "Where", Auto),
    ("scatter", "spacing", "Pattern", Range(0.0, 10.0, " m")),
    ("scatter", "clump", "Pattern", Range(0.0, 1.0, "")),
    ("scatter", "scale", "Pattern", Step(0.005, "×")),
    ("scatter", "tilt", "Pattern", Range(0.0, 90.0, "°")),
    ("scatter", "align", "Pattern", Range(0.0, 1.0, "")),
    ("scatter", "sink", "Pattern", Range(-1.0, 2.0, " m")),
    ("scatter", "avoid", "Keep free", Auto),
    ("scatter", "path", "Keep free", Auto),
    ("scatter", "paths", "Keep free", Auto),
    ("scatter", "path_width", "Keep free", Range(0.0, 20.0, " m")),
    ("scatter", "snow", "Look", Range(-1.0, 1.0, "")),
    ("scatter", "wind", "Look", Auto),
    ("scatter", "rt", "Look", Auto),
    ("scatter", "far", "Look", Step(1.0, " m")),
    ("scatter", "collide", "Look", Range(0.0, 3.0, " m")),
    ("zone", "size", "Zone", Step(0.5, " m")),
    ("zone", "near", "Zone", Step(1.0, " m")),
    ("zone", "stand_in", "Zone", Asset(AssetKind::Model)),
    ("camera", "pos", "Camera", Step(0.01, " m")),
    ("camera", "target", "Camera", Step(0.01, " m")),
    ("camera", "fov", "Camera", Range(5.0, 110.0, "°")),
    ("camera", "focus", "Camera", Range(0.0, 100.0, " m")),
    ("camera", "aperture", "Camera", Range(0.0, 1.0, "")),
    ("env", "sun_angle", "Sun and moon", Range(0.0, 360.0, "°")),
    ("env", "sun_height", "Sun and moon", Range(-20.0, 90.0, "°")),
    ("env", "sun_color", "Sun and moon", Color),
    ("env", "sun_strength", "Sun and moon", Log(0.0, 40.0, "")),
    ("env", "sun_size", "Sun and moon", Range(0.1, 10.0, "°")),
    ("env", "moon", "Sun and moon", Auto),
    ("env", "sky_image", "Sky", Asset(AssetKind::Sky)),
    ("env", "sky_turn", "Sky", Range(0.0, 360.0, "°")),
    ("env", "sky", "Sky", Log(0.0, 10.0, "×")),
    ("env", "zenith", "Sky", Color),
    ("env", "horizon", "Sky", Color),
    ("env", "clouds", "Sky", Range(0.0, 1.0, "")),
    ("env", "aurora", "Sky", Range(0.0, 3.0, "")),
    ("env", "fog", "Air and weather", Log(0.0, 0.3, "")),
    ("env", "fog_height", "Air and weather", Log(0.1, 200.0, " m")),
    ("env", "fog_far", "Air and weather", Range(10.0, 400.0, " m")),
    ("env", "wind", "Air and weather", Range(0.0, 4.0, "×")),
    ("env", "snowfall", "Air and weather", Range(0.0, 2.0, "")),
    ("env", "snow_cover", "Air and weather", Range(0.0, 1.0, "")),
    ("env", "exposure", "Picture", Log(0.05, 16.0, "")),
    ("env", "contrast", "Picture", Range(0.5, 2.0, "")),
    ("env", "saturation", "Picture", Range(0.0, 2.0, "")),
    ("env", "lift", "Picture", Color),
    ("env", "vignette", "Picture", Range(0.0, 1.5, "")),
];
/// Abschnitte, die es nur gibt, wenn das Ding sie hat
pub const PARTS: &[(&str, &str, &str)] =
    &[("light", "Light", "A lamp that moves with it"), ("fire", "Fire", "Flames that move with it")];

pub fn find(kind: &str, path: &str) -> Option<(usize, &'static str, Hint)> {
    // Ein `[[place]]` hat dieselben Schlüssel wie ein Ding, eine Lampe an einem Ding dieselben wie `[[light]]`
    let own = |k: &str, p: &str| HINTS.iter().position(|h| h.0 == k && h.1 == p).map(|i| (i, HINTS[i].2, HINTS[i].3));
    let part = path.split_once('.').filter(|(t, _)| PARTS.iter().any(|p| p.0 == *t));
    own(kind, path)
        .or_else(|| part.and_then(|(t, k)| own(t, k)))
        .or_else(|| own("entity", path).filter(|_| kind != "env"))
}
