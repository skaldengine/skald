//! Wie ein Schlüssel im Inspektor aussieht: Bereich, Einheit, Farbe, Auswahl. Was hier fehlt, richtet sich nach der Vorgabe.
mod decal;
mod effect;
mod env;
mod flat;
mod physics;
mod race;
mod steps;
mod traffic;

use crate::asset::AssetKind;
use {
    decal::DECAL, effect::EFFECT, env::ENV, flat::FLAT, physics::PHYSICS, race::RACE, steps::STEPS, traffic::TRAFFIC,
};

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
    /// Farbe, Helligkeit über 1, Deckung
    Bright,
    /// Mehrere Farben
    Colors,
    Asset(AssetKind),
    Assets(AssetKind),
    Choice(&'static [&'static str]),
    /// Punkte, jeder mit diesen Zahlen
    Points(&'static [&'static str]),
    /// Kurve durch Punkte: was die beiden Zahlen heißen, und womit eine leere anfängt
    Curve(&'static [&'static str], &'static [[f32; 2]]),
    /// Farbverlauf
    Ramp,
    /// Name eines Dings der Szene
    Thing,
    /// Stelle oder Name eines Dings
    Point,
    /// Zahlen in Zeilen zu so vielen
    Grid(usize),
    /// Nummern 1 bis 8 zum Ankreuzen
    Channels,
    /// Worte mit Leerzeichen dazwischen
    Words,
    /// Text über mehrere Zeilen
    Text,
    /// Nur zeigen, wenn es im Text steht
    Rare,
    /// Darf fehlen: das Aussehen, und womit es anfängt, wenn man es haben will
    Maybe(&'static Hint, &'static str),
    /// Wie das andere, aber nur ganze Zahlen ab dieser: Punkte eines Bildes, Spalten und Reihen
    Whole(&'static Hint, i32),
    /// Auswahl zwischen Werten verschiedener Art: wie er heißt und wie er im Text steht. Eine Liste zeigt ihre Zahlen
    Either(&'static [(&'static str, &'static str)]),
    /// Shader des Spiels, seine Werte am Material und am Ding
    Shader,
    Values,
    Shade,
    /// Dasselbe für die Teilchen seines Effekts
    Sparks,
    /// Liste von Tabellen dieser Art, siehe `list`
    Tables(&'static str),
    /// Niemand weiß, was hineingehört: Zahl, `true`, Liste, sonst ist es ein Text
    Free,
}
use Hint::*;

/// Art, Weg, Abschnitt, Aussehen. Die Reihenfolge ist die im Inspektor. Ohne Abschnitt: der ihrer Tabelle aus `names`
pub const HINTS: &[(&str, &str, &str, Hint)] = &[
    ("entity", "pos", "Transform", Step(0.01, " m")),
    ("entity", "rot", "Transform", Step(0.5, "°")),
    ("entity", "scale", "Transform", Step(0.005, "×")),
    ("entity", "ground", "Transform", Auto),
    ("entity", "model", "Look", Asset(AssetKind::Model)),
    ("entity", "character", "Look", Asset(AssetKind::Character)),
    ("entity", "paint", "Look", Auto),
    ("entity", "shade", "Look", Shade),
    ("entity", "tint", "Look", Tint),
    ("entity", "glow", "Look", Range(0.0, 20.0, "×")),
    ("entity", "snow", "Look", Range(-1.0, 1.0, "")),
    ("entity", "dirt", "Look", Range(0.0, 1.0, "")),
    ("entity", "dirt_color", "Look", Color),
    ("entity", "visible", "Look", Auto),
    ("entity", "wind", "Look", Auto),
    ("entity", "rt", "Look", Auto),
    ("entity", "rt_detail", "Look", Range(0.01, 1.0, "")),
    ("entity", "far", "Look", Step(1.0, " m")),
    ("entity", "channels", "Look", Channels),
    ("entity", "mark", "Look", Step(1.0, "")),
    ("entity", "collider.shape", "Collider", Choice(&["box", "sphere", "capsule", "cylinder", "hull", "mesh", "none"])),
    ("entity", "collider.size", "Collider", Step(0.01, " m")),
    ("entity", "collider.offset", "Collider", Step(0.01, " m")),
    ("entity", "mass", "Collider", Step(0.5, " kg")),
    ("entity", "collider.gravity", "Collider", Maybe(&Range(-1.0, 2.0, "×"), "1")),
    ("entity", "collider.drag", "Collider", Maybe(&Range(0.0, 10.0, " /s"), "0.15")),
    ("entity", "collider.spin_drag", "Collider", Maybe(&Range(0.0, 10.0, " /s"), "0.4")),
    ("entity", "collider.lock", "Collider", Words),
    ("entity", "collider.center", "Collider", Maybe(&Step(0.01, " m"), "[0, 0, 0]")),
    ("entity", "collider.belt", "Collider", Maybe(&Step(0.05, " m/s"), "[0, 0, 1]")),
    ("entity", "climb", "Collider", Auto),
    ("entity", "breaks", "Collider", Auto),
    ("entity", "falls", "Collider", Step(5.0, " kg")),
    ("entity", "name", "Script", Auto),
    ("entity", "group", "Script", Auto),
    ("entity", "tags", "Script", Words),
    ("entity", "save", "Script", Auto),
    ("entity", "parts", "Script", Rare),
    ("entity", "boat.size", "Boat", Step(0.01, " m")),
    ("entity", "boat.offset", "Boat", Step(0.01, " m")),
    ("entity", "boat.mass", "Boat", Step(1.0, " kg")),
    ("entity", "boat.ballast", "Boat", Range(0.0, 2.0, " m")),
    ("entity", "boat.bow", "Boat", Range(1.0, 8.0, "")),
    ("entity", "boat.speed", "Boat", Range(0.0, 40.0, " m/s")),
    ("entity", "boat.accel", "Boat", Range(0.0, 10.0, " m/s²")),
    ("entity", "boat.turn", "Boat", Range(0.0, 180.0, "°/s")),
    ("entity", "boat.skim", "Boat", Range(0.0, 1.0, "")),
    ("entity", "boat.wind", "Boat", Range(0.0, 5.0, "")),
    ("entity", "plane.speed", "Plane", Range(5.0, 300.0, " m/s")),
    ("entity", "plane.stall", "Plane", Range(2.0, 100.0, " m/s")),
    ("entity", "plane.accel", "Plane", Range(0.0, 20.0, " m/s²")),
    ("entity", "plane.glide", "Plane", Range(1.0, 50.0, "")),
    ("entity", "plane.load", "Plane", Range(1.0, 12.0, " g")),
    ("entity", "plane.roll", "Plane", Range(5.0, 400.0, "°/s")),
    ("entity", "plane.steady", "Plane", Range(0.0, 1.0, "")),
    ("entity", "plane.spool", "Plane", Range(0.0, 8.0, " s")),
    ("entity", "ladder.height", "Ladder", Step(0.01, " m")),
    ("entity", "ladder.width", "Ladder", Step(0.01, " m")),
    ("entity", "ladder.step", "Ladder", Step(0.01, " m")),
    ("entity", "ladder.first", "Ladder", Step(0.01, " m")),
    ("entity", "ladder.round", "Ladder", Step(0.001, " m")),
    ("entity", "rope.length", "Rope", Step(0.01, " m")),
    ("entity", "rope.end", "Rope", Step(0.01, " m")),
    ("entity", "rope.radius", "Rope", Step(0.001, " m")),
    ("place", "columns", "Rows", Words),
    ("place", "rows", "Rows", Rare),
    ("prefab", "prefab", "Prefab", Asset(AssetKind::Prefab)),
    ("prefab", "pos", "Transform", Step(0.01, " m")),
    ("prefab", "rot", "Transform", Step(0.5, "°")),
    ("prefab", "scale", "Transform", Step(0.005, "×")),
    ("prefab", "ground", "Transform", Auto),
    ("prefab", "name", "Script", Auto),
    ("prefab", "group", "Script", Auto),
    ("prefab", "without", "Prefab", Words),
    ("prefab", "set", "Prefab", Rare),
    ("light", "kind", "Light", Choice(&["point", "spot", "rect", "disc", "tube", "mesh"])),
    ("light", "pos", "Light", Step(0.01, " m")),
    ("light", "color", "Light", Color),
    ("light", "kelvin", "Light", Range(0.0, 12000.0, " K")),
    ("light", "power", "Light", Log(0.0, 1000.0, "")),
    ("light", "unit", "Light", Choice(&["power", "lm", "cd", "nits"])),
    ("light", "range", "Light", Log(0.0, 200.0, " m")),
    ("light", "radius", "Light", Log(0.0, 5.0, " m")),
    ("light", "dir", "Light", Step(0.01, "")),
    ("light", "target", "Light", Step(0.01, " m")),
    ("light", "outer", "Light", Range(0.0, 89.0, "°")),
    ("light", "inner", "Light", Range(0.0, 89.0, "°")),
    ("light", "roll", "Light", Range(-180.0, 180.0, "°")),
    ("light", "size", "Light", Step(0.01, " m")),
    ("light", "texture", "Light", Auto),
    ("light", "two_sided", "Light", Auto),
    ("light", "visible", "Light", Auto),
    ("light", "shadow", "Light", Auto),
    ("light", "gap", "Light", Range(0.0, 2.0, " m")),
    ("light", "fog", "Light", Range(0.0, 4.0, "×")),
    ("light", "flicker", "Light", Range(0.0, 1.0, "")),
    ("light", "curve", "Light", Choice(&["candle", "torch", "broken", "pulse", "beacon"])),
    ("light", "channels", "Light", Channels),
    ("fire", "pos", "Fire", Step(0.01, " m")),
    ("fire", "scale", "Fire", Log(0.05, 20.0, "×")),
    ("fire", "volume", "Fire", Auto),
    ("fire", "wide", "Fire", Log(0.1, 10.0, "×")),
    ("fire", "tall", "Fire", Log(0.1, 10.0, "×")),
    ("fire", "taper", "Fire", Range(0.0, 1.0, "")),
    ("fire", "bright", "Fire", Range(0.0, 2.0, "")),
    ("fire", "tint", "Fire", Color),
    ("fire", "power", "Fire", Log(0.0, 200.0, "")),
    ("fire", "color", "Fire", Color),
    ("fire", "light_at", "Fire", Step(0.01, " m")),
    ("fire", "range", "Fire", Log(0.5, 200.0, " m")),
    ("fire", "fog", "Fire", Range(0.0, 4.0, "×")),
    ("mist", "pos", "Mist", Step(0.01, " m")),
    ("mist", "size", "Mist", Step(0.05, " m")),
    ("mist", "rot", "Mist", Step(0.5, "°")),
    ("mist", "shape", "Mist", Choice(&["ellipsoid", "box", "cylinder", "cone"])),
    ("mist", "color", "Mist", Color),
    ("mist", "density", "Mist", Log(0.0, 2.0, "")),
    ("mist", "soft", "Mist", Range(0.0, 1.0, "")),
    ("mist", "clumps", "Mist", Range(0.0, 1.0, "")),
    ("mist", "rise", "Mist", Range(-2.0, 4.0, " m/s")),
    ("mist", "dust", "Mist", Range(0.0, 2.0, "")),
    ("indoor", "pos", "Where", Step(0.01, " m")),
    ("indoor", "size", "Where", Step(0.05, " m")),
    ("indoor", "turn", "Where", Range(-180.0, 180.0, "°")),
    ("indoor", "amount", "Light", Range(0.0, 1.0, "")),
    ("indoor", "fade", "Light", Log(0.0, 20.0, " m")),
    ("water", "path", "Water", Points(&["x", "y", "z", "width"])),
    ("water", "pos", "Water", Step(0.01, " m")),
    ("water", "size", "Water", Step(0.1, " m")),
    ("water", "color", "Water", Color),
    ("water", "flow", "Water", Range(0.0, 8.0, " m/s")),
    ("water", "waves", "Water", Range(0.0, 2.0, "")),
    ("water", "clear", "Water", Log(0.0, 40.0, " m")),
    ("water", "foam", "Water", Range(0.0, 3.0, "")),
    ("water", "rain", "Water", Range(0.0, 1.0, "")),
    ("water", "shader", "Water", Shader),
    ("water", "values", "Water", Values),
    ("water", "top", "Water", Step(0.01, " m")),
    ("water", "bottom", "Water", Step(0.01, " m")),
    ("water", "volume", "Water", Range(0.0, 50.0, " m³/s")),
    ("water", "fill", "Water", Points(&["x", "y", "z"])),
    ("water", "springs", "Water", Rare),
    ("water", "sim.cell", "", Range(0.05, 2.0, " m")),
    ("water", "sim.center", "", Step(0.1, " m")),
    ("water", "sim.size", "", Step(0.1, " m")),
    ("water", "sim.edge", "", Choice(&["wall", "open", "sea"])),
    ("water", "sim.rough", "", Range(0.0, 5.0, "")),
    ("water", "sim.reach", "", Range(10.0, 500.0, " m")),
    ("water", "swell.height", "", Range(0.0, 8.0, " m")),
    ("water", "swell.length", "", Range(5.0, 200.0, " m")),
    ("water", "swell.dir", "", Range(0.0, 360.0, "°")),
    ("water", "swell.spread", "", Range(0.0, 1.0, "")),
    ("water", "sea.wind", "", Range(0.0, 32.0, " m/s")),
    ("water", "sea.dir", "", Range(0.0, 360.0, "°")),
    ("water", "sea.fetch", "", Range(1.0, 1000.0, " km")),
    ("water", "sea.delay", "", Range(0.0, 600.0, " s")),
    ("water", "sea.sharp", "", Range(0.0, 1.0, "")),
    ("scatter", "models", "What", Assets(AssetKind::Model)),
    ("scatter", "count", "What", Step(1.0, "")),
    ("scatter", "seed", "What", Step(0.1, "")),
    ("scatter", "center", "Where", Step(0.05, " m")),
    ("scatter", "radius", "Where", Step(0.05, " m")),
    ("scatter", "on", "Where", Words),
    ("scatter", "max_slope", "Where", Range(0.0, 90.0, "°")),
    ("scatter", "height", "Where", Step(0.1, " m")),
    ("scatter", "along", "Where", Points(&["x", "z"])),
    ("scatter", "areas", "Where", Rare),
    ("scatter", "margin", "Where", Range(0.0, 20.0, " m")),
    ("scatter", "row", "Pattern", Range(0.0, 20.0, " m")),
    ("scatter", "spacing", "Pattern", Range(0.0, 10.0, " m")),
    ("scatter", "clump", "Pattern", Range(0.0, 1.0, "")),
    ("scatter", "scale", "Pattern", Step(0.005, "×")),
    ("scatter", "tilt", "Pattern", Range(0.0, 90.0, "°")),
    ("scatter", "align", "Pattern", Range(0.0, 1.0, "")),
    ("scatter", "sink", "Pattern", Range(-1.0, 2.0, " m")),
    ("scatter", "avoid", "Keep free", Points(&["x", "z", "radius"])),
    ("scatter", "path", "Keep free", Points(&["x", "z"])),
    ("scatter", "paths", "Keep free", Rare),
    ("scatter", "path_width", "Keep free", Range(0.0, 20.0, " m")),
    ("scatter", "snow", "Look", Range(-1.0, 1.0, "")),
    ("scatter", "wind", "Look", Auto),
    ("scatter", "rt", "Look", Auto),
    ("scatter", "far", "Look", Step(1.0, " m")),
    ("scatter", "collide", "Look", Range(0.0, 3.0, " m")),
    ("zone", "scene", "Zone", Auto),
    ("zone", "pos", "Zone", Step(0.01, " m")),
    ("zone", "size", "Zone", Step(0.5, " m")),
    ("zone", "near", "Zone", Step(1.0, " m")),
    ("zone", "stand_in", "Zone", Asset(AssetKind::Model)),
    ("camera", "pos", "Camera", Step(0.01, " m")),
    ("camera", "target", "Camera", Step(0.01, " m")),
    ("camera", "fov", "Camera", Range(5.0, 110.0, "°")),
    ("camera", "focus", "Camera", Range(0.0, 100.0, " m")),
    ("camera", "focus_on", "Camera", Auto),
    ("camera", "aperture", "Camera", Range(0.0, 1.0, "")),
    ("camera", "lens.fstop", "", Range(0.0, 22.0, "")),
    ("camera", "lens.blades", "", Step(0.05, "")),
    ("camera", "lens.turn", "", Range(0.0, 180.0, "°")),
    ("camera", "lens.cats_eye", "", Range(0.0, 1.0, "")),
    ("camera", "lens.squeeze", "", Range(1.0, 2.0, "×")),
    ("camera", "lens.blur", "", Range(0.0, 0.05, "")),
];

pub fn find(kind: &str, path: &str) -> Option<(usize, &'static str, Hint)> {
    // Ein `[[place]]` hat dieselben Schlüssel wie ein Ding, eine Lampe an einem Ding dieselben wie `[[light]]`
    let own = |k: &str, p: &str| {
        let mut all = HINTS
            .iter()
            .chain(ENV)
            .chain(PHYSICS)
            .chain(EFFECT)
            .chain(DECAL)
            .chain(RACE)
            .chain(FLAT)
            .chain(STEPS)
            .chain(TRAFFIC)
            .enumerate();
        all.find(|(_, h)| h.0 == k && h.1 == p).map(|(i, h)| (i, h.2, h.3))
    };
    let part = path.split_once('.').filter(|(t, _)| ["light", "fire", "effect"].contains(t));
    own(kind, path)
        .or_else(|| part.and_then(|(t, k)| own(t, k)))
        .or_else(|| own("entity", path).filter(|_| kind != "env" && kind != "camera"))
}
