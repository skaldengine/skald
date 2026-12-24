//! Fertige Shader zum Mitnehmen: kleine Dateien in `shaders/` dieser Crate, fest eingebaut. `skald recipe hologram` und der
//! Bereich „Shaders“ des Editors legen sie ins Spiel. Der Kopf jeder Datei sagt, was sie macht, und zeigt eingerückt die
//! Zeilen, die in `materials.toml` oder in die Szene gehören. Eigene Shader dürfen das ebenso tun.
use toml::{Table, Value};

macro_rules! files {
    ($($n:literal),*) => { &[$(($n, include_str!(concat!("../shaders/", $n, ".slang")))),*] }
}
/// Name → Quelltext
pub const READY: &[(&str, &str)] = files!(
    "afterimage",
    "bricks",
    "circuit",
    "comic",
    "cosmos",
    "crt",
    "dissolve",
    "fireflies",
    "flag",
    "gem",
    "glitch",
    "glow",
    "halo",
    "hatch",
    "heat",
    "hologram",
    "ice",
    "jelly",
    "lava",
    "life",
    "marble",
    "night_vision",
    "oil",
    "old_film",
    "outline",
    "pearl",
    "portal",
    "prototype",
    "rain_glass",
    "retro",
    "rooms",
    "rune",
    "scales",
    "scan",
    "shield",
    "snowcap",
    "speed_lines",
    "thermal",
    "tilt_shift",
    "toon",
    "toon_water",
    "triplanar",
    "underwater",
    "velvet",
    "vines",
    "water_light",
    "waves",
    "wound",
    "xray"
);

/// Erste Zeile ohne Zeichen für den Kommentar
pub fn about(t: &str) -> &str {
    let first = t.lines().next().unwrap_or_default();
    if first.starts_with("//") { first.trim_start_matches('/').trim() } else { "" }
}
/// Kommentar am Anfang
pub fn head(t: &str) -> impl Iterator<Item = &str> {
    t.lines().take_while(|l| l.starts_with("//"))
}
/// Eingerückte Zeilen im Kopf, die mit einer Tabelle beginnen
pub fn tables(t: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for l in head(t) {
        match l.strip_prefix("//     ") {
            Some(l) => *out.last_mut().unwrap() += &format!("{l}\n"),
            None => out.push(String::new()),
        }
    }
    out.retain(|b| b.starts_with('['));
    out
}
/// Was der Kopf zu benutzen vorschlägt: `screen`, `water`, `compute` oder der Name eines Materials, und dessen Werte. Was
/// sich nicht lesen lässt, fehlt
pub fn usage(t: &str) -> Vec<(String, Table)> {
    let mut out = vec![];
    for (k, v) in tables(t).iter().filter_map(|t| t.parse::<Table>().ok()).flatten() {
        match v {
            Value::Table(t) => out.push((k, t)),
            Value::Array(a) => out.extend(a.into_iter().filter_map(|v| Some((k.clone(), v.as_table()?.clone())))),
            _ => {}
        }
    }
    out
}

#[test]
fn a_head_says_how_to_use_it() {
    let of = |n: &str| usage(READY.iter().find(|r| r.0 == n).unwrap().1);
    let rune = &of("rune")[0];
    assert_eq!((rune.0.as_str(), rune.1["shader"].as_str()), ("rune", Some("rune")));
    assert!(rune.1["decal"].is_table());
    assert_eq!(of("retro")[0].0, "screen");
    assert!(usage("void surface() {}\n//     [late]").is_empty());
    assert_eq!((about("// Rock: grey\nx"), about("void f();")), ("Rock: grey", ""));
}
