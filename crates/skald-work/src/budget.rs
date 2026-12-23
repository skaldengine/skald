//! Grenzen je Szene aus `budget.toml` und der Vergleich mit dem, was gemessen wurde.
//! ```toml
//! [all]              # gilt überall, wo eine Szene nichts Eigenes sagt
//! step_ms = 4
//! [scene.klamm]
//! step_ms = 2.5
//! parts = { physics = 0.8 }
//! ```
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Was man begrenzen kann: Name, Einheit, Bedeutung. `true`: mehr ist besser
const KEYS: [(&str, &str, bool); 13] = [
    ("step_ms", "ms", false),
    ("step_worst_ms", "ms", false),
    ("draw_ms", "ms", false),
    ("gpu_ms", "ms", false),
    ("frame_ms", "ms", false),
    ("frame_worst_ms", "ms", false),
    ("stutters", "", false),
    ("allocs", "", false),
    ("alloc_kb", "KB", false),
    ("ram_mb", "MB", false),
    ("vram_mb", "MB", false),
    ("load_s", "s", false),
    ("fps", "", true),
];

/// Grenzen einer Szene
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Limits {
    #[serde(flatten)]
    pub values: BTreeMap<String, toml::Value>,
}
/// Was gemessen wurde, unter denselben Namen. Was fehlt, wurde nicht gemessen
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    pub values: BTreeMap<String, f32>,
    /// Zeit je Abschnitt in ms
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, f32>,
}
/// Eine Grenze, die nicht hielt
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    pub what: String,
    pub limit: f32,
    pub got: f32,
    pub unit: &'static str,
}
impl std::fmt::Display for Over {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let gap = if self.unit.is_empty() { "" } else { " " };
        let word = if self.got > self.limit { "more" } else { "less" };
        write!(f, "{} is {:.2}{gap}{}, {word} than the {} allowed", self.what, self.got, self.unit, self.limit)
    }
}
/// Eine ganze `budget.toml`
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    #[serde(default)]
    all: Checked,
    #[serde(default)]
    scene: BTreeMap<String, Checked>,
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Checked {
    values: BTreeMap<String, f32>,
    parts: BTreeMap<String, f32>,
}
impl<'de> Deserialize<'de> for Checked {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = Limits::deserialize(d)?;
        Self::read(raw).map_err(|e| serde::de::Error::custom(format!("{e:#}")))
    }
}
impl Checked {
    fn read(raw: Limits) -> Result<Self> {
        let mut out = Self::default();
        let num = |k: &str, v: &toml::Value| {
            let v = v.as_float().or(v.as_integer().map(|i| i as f64));
            v.with_context(|| format!("'{k}' has to be a number")).map(|v| v as f32)
        };
        for (k, v) in &raw.values {
            if k == "parts" {
                let t = v.as_table().context("'parts' has to be a table, for example parts = { physics = 1.0 }")?;
                for (k, v) in t {
                    out.parts.insert(k.clone(), num(k, v)?);
                }
                continue;
            }
            let known = KEYS.map(|k| k.0).join(", ");
            ensure!(KEYS.iter().any(|x| x.0 == k), "unknown limit '{k}'. Known: {known}, parts");
            out.values.insert(k.clone(), num(k, v)?);
        }
        Ok(out)
    }
}
impl Table {
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).context("budget.toml")
    }
    /// Hat jemand für diese Szene irgendetwas begrenzt?
    pub fn cares(&self, scene: &str) -> bool {
        let any = |c: &Checked| !c.values.is_empty() || !c.parts.is_empty();
        any(&self.all) || self.scene.get(scene).is_some_and(any)
    }
    /// Szenen mit eigenen Grenzen
    pub fn scenes(&self) -> impl Iterator<Item = &str> {
        self.scene.keys().map(|k| &k[..])
    }
    /// Alle Grenzen, die für diese Szene gelten: ihre eigenen, dann die für alle
    pub fn of(&self, scene: &str) -> Measured {
        let mut m = Measured { values: self.all.values.clone(), parts: self.all.parts.clone() };
        if let Some(s) = self.scene.get(scene) {
            m.values.extend(s.values.clone());
            m.parts.extend(s.parts.clone());
        }
        m
    }
    /// Was über seiner Grenze liegt, das Schlimmste zuerst. Nur was auch gemessen wurde
    pub fn over(&self, scene: &str, got: &Measured) -> Vec<Over> {
        let limits = self.of(scene);
        let mut out = vec![];
        for (k, limit) in limits.values {
            let (Some(got), Some(key)) = (got.values.get(&k), KEYS.iter().find(|x| x.0 == k)) else { continue };
            if if key.2 { *got < limit } else { *got > limit } {
                out.push(Over { what: k, limit, got: *got, unit: key.1 });
            }
        }
        for (k, limit) in limits.parts {
            // Ein Abschnitt, den es nicht gab, kostete nichts
            let got = got.parts.get(&k).copied().unwrap_or(0.0);
            if got > limit {
                out.push(Over { what: format!("part '{k}'"), limit, got, unit: "ms" });
            }
        }
        let worse = |o: &Over| (o.got.max(1e-6) / o.limit.max(1e-6)).ln().abs();
        out.sort_by(|a, b| worse(b).total_cmp(&worse(a)));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn got(v: &[(&str, f32)], p: &[(&str, f32)]) -> Measured {
        let map = |v: &[(&str, f32)]| v.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        Measured { values: map(v), parts: map(p) }
    }
    const TEXT: &str = "[all]\nstep_ms = 4\nfps = 60\n[scene.klamm]\nstep_ms = 2.5\nparts = { physics = 0.5 }\n";
    #[test]
    fn a_scene_overrides_what_holds_for_all() {
        let t = Table::parse(TEXT).unwrap();
        let g = got(&[("step_ms", 3.0), ("fps", 50.0), ("gpu_ms", 99.0)], &[("physics", 2.0)]);
        let names = |s: &str| t.over(s, &g).iter().map(|o| o.what.clone()).collect::<Vec<_>>();
        assert_eq!(names("klamm"), ["part 'physics'", "step_ms", "fps"]);
        assert_eq!(names("hoehle"), ["fps"]);
        assert_eq!(t.over("hoehle", &g)[0].to_string(), "fps is 50.00, less than the 60 allowed");
    }
    #[test]
    fn wrong_names_say_what_exists() {
        let e = format!("{:#}", Table::parse("[all]\nstep = 4\n").unwrap_err());
        assert!(e.contains("unknown limit 'step'") && e.contains("step_ms"), "{e}");
        assert!(Table::parse("[al]\n").is_err());
    }
    #[test]
    fn nobody_cares_without_a_limit() {
        assert!(!Table::default().cares("klamm"));
        assert!(Table::parse(TEXT).unwrap().cares("hoehle"));
    }
}
