//! Vorlagen: fertige Autos, von denen eine Datei nur abweicht.
use anyhow::{Result, bail};

pub const PRESETS: [(&str, &str); 9] = [
    ("hatchback", include_str!("../../presets/hatchback.toml")),
    ("muscle", include_str!("../../presets/muscle.toml")),
    ("gt", include_str!("../../presets/gt.toml")),
    ("rally", include_str!("../../presets/rally.toml")),
    ("kart", include_str!("../../presets/kart.toml")),
    ("truck", include_str!("../../presets/truck.toml")),
    ("bike", include_str!("../../presets/bike.toml")),
    ("bicycle", include_str!("../../presets/bicycle.toml")),
    ("tank", include_str!("../../presets/tank.toml")),
];

pub fn table(name: &str) -> Result<toml::Table> {
    match PRESETS.iter().find(|p| p.0 == name) {
        Some(p) => Ok(p.1.parse()?),
        None => bail!("preset '{name}' does not exist. Allowed: {}", PRESETS.map(|p| p.0).join(", ")),
    }
}
/// Werte darüberlegen, Tabellen Schlüssel für Schlüssel
pub fn merge(to: &mut toml::Table, from: toml::Table) {
    for (k, v) in from {
        match (to.get_mut(&k), v) {
            (Some(toml::Value::Table(a)), toml::Value::Table(b)) => merge(a, b),
            (_, v) => drop(to.insert(k, v)),
        }
    }
}
