//! `[surface]`: wie Oberflächen Schall schlucken und durchlassen und wie sie klingen, wenn etwas darauf trifft.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Surface {
    /// Materialien und Modelle, die dazugehören, `*` am Anfang oder Ende steht für alles
    pub names: Vec<String>,
    /// Anteil, den sie schluckt: tief, mittel, hoch
    pub absorb: Option<[f32; 3]>,
    /// kg/m³. Schweres lässt weniger durch
    pub density: Option<f32>,
    /// Woraus sie klingt, wenn es keine Aufnahme gibt: wood, stone, metal, glass
    pub strike: Option<String>,
}
impl Surface {
    /// Namen aus mehreren Dateien zusammen, alles andere darf nur einmal dastehen
    pub(super) fn join(&mut self, o: Self) -> bool {
        fn one<T>(a: &mut Option<T>, b: Option<T>) -> bool {
            let ok = a.is_none() || b.is_none();
            *a = a.take().or(b);
            ok
        }
        self.names.extend(o.names);
        let absorb = one(&mut self.absorb, o.absorb);
        let density = one(&mut self.density, o.density);
        one(&mut self.strike, o.strike) && absorb && density
    }
}
/// Absorption bei 200, 1200 und 5500 Hz (nach den üblichen Tabellen der Raumakustik, Fels rau), Dichte
type Row = (&'static str, [f32; 3], f32, &'static str, &'static [&'static str]);
const BUILT_IN: &[Row] = &[
    ("stone", [0.05, 0.07, 0.11], 2500.0, "stone", &["stone*", "stein*", "rock*", "fels*", "cliff*", "cave*", "wall*"]),
    ("brick", [0.03, 0.05, 0.07], 1900.0, "stone", &["brick*", "ziegel*", "mauer*", "marble*", "tile*", "concrete*"]),
    ("plaster", [0.12, 0.06, 0.05], 1100.0, "stone", &["plaster*", "putz*", "kalk*"]),
    ("wood", [0.16, 0.10, 0.09], 620.0, "wood", &["wood*", "holz*", "plank*", "brett*", "bark*", "rinde*", "trunk*"]),
    ("metal", [0.04, 0.05, 0.07], 7800.0, "metal", &["metal*", "iron*", "eisen*", "stahl*", "steel*", "gold*"]),
    ("glass", [0.20, 0.06, 0.03], 2500.0, "glass", &["glass*", "glas*", "ice*", "eis"]),
    ("grass", [0.15, 0.45, 0.70], 1300.0, "", &["grass*", "gras*", "moss*", "moos*", "wiese*", "meadow*"]),
    ("earth", [0.15, 0.35, 0.55], 1500.0, "", &["earth*", "erde*", "dirt*", "mud*", "soil*", "ground*", "boden*"]),
    ("gravel", [0.25, 0.60, 0.70], 1700.0, "stone", &["gravel*", "kies*", "sand*"]),
    ("snow", [0.45, 0.85, 0.95], 300.0, "", &["snow*", "schnee*"]),
    ("water", [0.01, 0.015, 0.03], 1000.0, "", &["water*", "wasser*"]),
    ("cloth", [0.10, 0.45, 0.65], 400.0, "", &["cloth*", "tuch*", "stoff*", "leather*", "leder*", "carpet*"]),
    ("leaves", [0.08, 0.30, 0.60], 30.0, "", &["leaves*", "leaf*", "laub*", "blatt*", "foliage*", "nadel*"]),
    ("flesh", [0.20, 0.45, 0.50], 1050.0, "", &["flesh*", "fleisch*", "skin*", "haut*"]),
];
/// Alle Oberflächen, die eingebauten und die eigenen
#[derive(Clone, Debug)]
pub struct Surfaces(Vec<Known>);
#[derive(Clone, Debug)]
pub struct Known {
    pub name: String,
    /// Namen aus `sound.toml`. Sie gehen vor
    own: Vec<String>,
    names: &'static [&'static str],
    pub absorb: [f32; 3],
    pub density: f32,
    pub strike: String,
}
fn fits(pattern: &str, n: &str) -> bool {
    match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
        (Some(p), Some(_)) => n.contains(p.trim_end_matches('*')),
        (Some(p), None) => n.ends_with(p),
        (None, Some(p)) => n.starts_with(p),
        _ => n == pattern,
    }
}
impl Surfaces {
    pub(super) fn build(mut own: BTreeMap<String, Surface>) -> Self {
        let mut all: Vec<Known> = BUILT_IN
            .iter()
            .map(|(n, absorb, density, strike, names)| {
                let o = own.remove(*n).unwrap_or_default();
                Known {
                    name: n.to_string(),
                    own: o.names,
                    names,
                    absorb: o.absorb.unwrap_or(*absorb),
                    density: o.density.unwrap_or(*density),
                    strike: o.strike.unwrap_or(strike.to_string()),
                }
            })
            .collect();
        all.extend(own.into_iter().map(|(name, o)| Known {
            own: if o.names.is_empty() { vec![format!("{name}*")] } else { o.names },
            name,
            names: &[],
            absorb: o.absorb.unwrap_or([0.1, 0.2, 0.3]),
            density: o.density.unwrap_or(1500.0),
            strike: o.strike.unwrap_or_default(),
        }));
        Self(all)
    }
    pub fn get(&self, i: usize) -> &Known {
        &self.0[i.min(self.0.len() - 1)]
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|s| s.name == name)
    }
    /// Oberfläche nach Material- oder Modellnamen, der erste passende zählt
    pub fn find<'a>(&self, names: impl IntoIterator<Item = &'a str> + Clone) -> Option<usize> {
        let own = |s: &Known, n: &str| s.own.iter().any(|p| fits(p, n));
        let known = |s: &Known, n: &str| s.names.iter().any(|p| fits(p, n));
        let by = |f: &dyn Fn(&Known, &str) -> bool| {
            names.clone().into_iter().find_map(|n| self.0.iter().position(|s| f(s, n)))
        };
        by(&own).or_else(|| by(&known))
    }
    pub fn names(&self) -> String {
        self.0.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn own_names_come_first() {
        let own = Surface { names: vec!["stone_soft*".into(), "*_fell".into()], ..Default::default() };
        let s = Surfaces::build([("cloth".to_string(), own)].into());
        let name = |n: &str| s.find([n]).map(|i| s.get(i).name.clone());
        assert_eq!(name("stone_soft_a").unwrap(), "cloth");
        assert_eq!(name("wolf_fell").unwrap(), "cloth");
        assert_eq!(name("stone_a").unwrap(), "stone");
        assert_eq!(name("xyz"), None);
    }
}
