//! Einstellungen des Spielers: Werte, Tastenbelegung, Qualitätsstufe. Gespeichert wird nur, was von der Vorgabe
//! abweicht. Was sie bewirken, steht in `effect` und im Programm, das Fenster und Karte besitzt.
mod binds;
mod desk;
mod effect;
mod file;
mod machine;
mod option;
#[cfg(test)]
mod tests;
mod value;

pub use binds::Clash;
pub use desk::{Desk, Rumble, Stats};
pub use effect::{Deadzone, Volumes};
pub use file::system_language;
pub use machine::{Machine, Pick};
pub use option::{Catalog, Opt, Section};
pub use value::Val;

use crate::{Folder, input::Actions};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use skald_packages::Packages;
use skald_render::PRESETS;
use std::{collections::BTreeMap, sync::Arc};

const PRESET: &str = "graphics.preset";

/// Was der Spieler gewählt hat. Steht auch in Aufzeichnungen
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// Qualitätsstufe, von der aus `values` abweicht. Leer = die Vorgabe des Spiels
    #[serde(skip_serializing_if = "String::is_empty")]
    pub preset: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, Val>,
    /// `keys.dodge` oder `pad.dodge` und die Tasten dazu
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub binds: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub welcomed: bool,
}
impl Saved {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Settings {
    pub catalog: Arc<Catalog>,
    pub actions: Arc<Actions>,
    pub saved: Saved,
}
impl Settings {
    /// Alles auf Vorgabe
    pub fn new(a: &Folder) -> Result<Self> {
        Ok(Self::with(Catalog::of(a)?, Actions::of(a)?))
    }
    pub fn builtin() -> Self {
        Self::with(Catalog::builtin(), Actions::builtin())
    }
    /// Aus dem Text von `input.toml` und `settings.toml`
    pub fn of_text(keys: &str, options: &str) -> Result<Self> {
        Self::with_packages(&Packages::default(), keys, options)
    }
    pub fn with_packages(packs: &Packages, keys: &str, options: &str) -> Result<Self> {
        let mut c = Catalog::builtin();
        c.add_packages(packs)?;
        c.add(options).context("settings.toml")?;
        let mut all = Actions::under(packs)?;
        all.add(keys).context("input.toml")?;
        Ok(Self::with(c, all))
    }
    /// Beide Dateien des Spiels neu lesen und behalten, was der Spieler eingestellt hat
    pub fn again(&self, a: &Folder) -> Result<Self> {
        Ok(Self { saved: self.saved.clone(), ..Self::new(a)? })
    }
    fn with(mut c: Catalog, a: Actions) -> Self {
        c.add_holds(&a);
        Self { catalog: c.into(), actions: a.into(), saved: Saved::default() }
    }
    /// Stufe, von der die einzelnen Werte ausgehen
    pub fn base(&self) -> &str {
        let own = &self.saved.preset;
        if own.is_empty() { self.catalog.get(PRESET).map_or("high", |o| o.default.text()) } else { own }
    }
    fn default_of(&self, o: &Opt) -> Val {
        let at = PRESETS.iter().position(|p| *p == self.base()).unwrap_or(2);
        o.presets.get(at).unwrap_or(&o.default).clone()
    }
    pub fn default(&self, key: &str) -> Val {
        self.catalog.get(key).map(|o| self.default_of(o)).unwrap_or_default()
    }
    /// Weicht ein Wert von der Stufe ab?
    fn custom(&self) -> bool {
        self.catalog.list.iter().any(|o| !o.presets.is_empty() && self.saved.values.contains_key(&o.key))
    }
    /// Wert einer Option. Gibt es sie nicht, `false`
    pub fn get(&self, key: &str) -> Val {
        if key == PRESET {
            return if self.custom() { "custom" } else { self.base() }.into();
        }
        self.saved.values.get(key).cloned().unwrap_or_else(|| self.default(key))
    }
    /// Ausdrücklich gewählt?
    pub fn chosen(&self, key: &str) -> bool {
        if key == PRESET { !self.saved.preset.is_empty() } else { self.saved.values.contains_key(key) }
    }
    pub fn set(&mut self, key: &str, v: Val) -> Result<(), String> {
        let o = self.catalog.get(key).ok_or_else(|| option::unknown(key))?;
        let v = o.fit(v)?;
        if key == PRESET {
            if v.text() != "custom" {
                self.saved.preset = v.text().into();
                self.drop_values(|o| !o.presets.is_empty());
            }
        } else if v == self.default_of(o) {
            self.saved.values.remove(key);
        } else {
            self.saved.values.insert(key.into(), v);
        }
        Ok(())
    }
    fn drop_values(&mut self, which: impl Fn(&Opt) -> bool) {
        let c = self.catalog.clone();
        self.saved.values.retain(|k, _| c.get(k).is_some_and(|o| !which(o)));
    }
    /// Eine Option, einen Abschnitt oder mit "" alles auf Vorgabe. Die Stufe bleibt, sie gehört zur Karte
    pub fn reset(&mut self, what: &str) {
        self.drop_values(|o| what.is_empty() || o.key == what || o.section() == what);
        if what.is_empty() || what == "controls" {
            self.saved.binds.clear();
        }
    }
    /// Lässt sich die Option gerade benutzen? Sonst der Grund: `when`, `needs` oder `hidden`
    pub fn blocked(&self, o: &Opt, m: &Machine) -> Option<&'static str> {
        if self.catalog.hidden.contains(&o.key) {
            return Some("hidden");
        }
        if !o.needs.is_empty() && !m.can.contains(&o.needs) {
            return Some("needs");
        }
        o.when.iter().any(|(k, w)| !w.holds(&self.get(k))).then_some("when")
    }
    /// Sprache, in der das Spiel gerade spricht
    pub fn language(&self) -> &str {
        let all = &self.catalog.languages;
        let find = |l: &str| all.iter().find(|a| *a == l).map(|a| &a[..]);
        let own = self.saved.values.get("game.language").and_then(|v| find(v.text()));
        own.or_else(|| find(system_language())).or(all.first().map(|a| &a[..])).unwrap_or("en")
    }
}
