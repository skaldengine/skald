mod binds;
mod desk;
mod devices;
mod effect;
mod file;
mod machine;
mod option;
mod scene;
#[cfg(test)]
mod tests;
mod value;

pub use binds::Clash;
pub use desk::{Desk, Pulls, Rumble, Stats};
pub use devices::OfDevice;
pub use effect::{Deadzone, Volumes};
pub use file::system_language;
pub use machine::{Machine, Pick};
pub use option::{Catalog, Opt, Section};
pub use scene::{OfScene, Presets, Source};
pub use value::Val;

use crate::{Folder, input::Actions};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use skald_packages::Packages;
use skald_render::PRESETS;
use std::{collections::BTreeMap, sync::Arc};

const PRESET: &str = "graphics.preset";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub preset: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub guess: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, Val>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub named: BTreeMap<String, Val>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub binds: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub wheel: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub devices: BTreeMap<String, OfDevice>,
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
    pub scene: Arc<OfScene>,
    pub flat: bool,
}
impl Settings {
    pub fn new(a: &Folder) -> Result<Self> {
        Ok(Self::with(Catalog::of(a)?, Actions::of(a)?))
    }
    pub fn builtin() -> Self {
        Self::with(Catalog::builtin(), Actions::builtin())
    }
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
    pub fn again(&self, a: &Folder) -> Result<Self> {
        let (saved, scene) = (self.saved.clone(), self.scene.clone());
        Ok(Self { saved, scene, flat: self.flat, ..Self::new(a)? })
    }
    pub fn with_example(&self, a: &Folder) -> Result<Self> {
        let at = a.packs.lent("input.toml");
        let text = at.as_ref().map(crate::files::read_to_string).transpose()?.unwrap_or_default();
        let actions = self.actions.with_example(&text, &a.packs);
        let actions = actions.with_context(|| format!("error in {}", at.unwrap_or_default().display()))?;
        Ok(Self { actions: actions.into(), ..self.clone() })
    }
    pub fn take_over(&mut self, saved: &Saved) {
        self.saved = saved.clone();
        let known = |k: &str| k.split_once('.').is_some_and(|k| self.actions.get(k.1).is_some());
        self.saved.binds.retain(|k, _| known(k));
    }
    fn with(mut c: Catalog, a: Actions) -> Self {
        c.add_holds(&a);
        Self { catalog: c.into(), actions: a.into(), ..Self::default() }
    }
    pub fn base(&self) -> &str {
        let own = &self.saved.preset;
        if own.is_empty() { self.catalog.get(PRESET).map_or("high", |o| o.default.text()) } else { own }
    }
    fn level(&self) -> usize {
        PRESETS.iter().position(|p| *p == self.base()).unwrap_or(2)
    }
    fn default_of(&self, o: &Opt) -> Val {
        let at = self.level();
        self.scene.get(at, &o.key).or_else(|| o.presets.get(at)).unwrap_or(&o.default).clone()
    }
    pub fn default_value(&self, key: &str) -> Val {
        self.catalog.get(key).map(|o| self.default_of(o)).unwrap_or_default()
    }
    fn custom(&self) -> bool {
        let own = |o: &Opt| self.chosen(&o.key) && self.get(&o.key) != self.default_of(o);
        self.catalog.list.iter().any(|o| !o.presets.is_empty() && own(o))
    }
    fn differs(&self, key: &str) -> bool {
        self.saved.named.get(key).is_some_and(|v| *v != self.default_value(key))
    }
    pub fn get(&self, key: &str) -> Val {
        if key == PRESET {
            return if self.custom() { "custom" } else { self.base() }.into();
        }
        let own = self.saved.value(key).or_else(|| self.saved.named.get(key));
        own.cloned().unwrap_or_else(|| self.default_value(key))
    }
    pub fn chosen(&self, key: &str) -> bool {
        if key == PRESET {
            return !self.is_open();
        }
        self.saved.value(key).is_some() || self.saved.named.contains_key(key)
    }
    pub fn is_open(&self) -> bool {
        self.saved.guess || self.saved.preset.is_empty()
    }
    pub fn guess(&mut self, preset: &str) {
        (self.saved.preset, self.saved.guess) = (preset.into(), true);
    }
    pub fn set(&mut self, key: &str, v: Val) -> Result<(), String> {
        let o = self.catalog.get(key).ok_or_else(|| option::unknown(key))?;
        let v = o.fit(v)?;
        if key == PRESET {
            if v.text() != "custom" {
                (self.saved.preset, self.saved.guess) = (v.text().into(), false);
                self.drop_values(|o| !o.presets.is_empty());
            }
            return Ok(());
        }
        self.saved.named.remove(key);
        if o.presets.is_empty() && v == self.default_of(o) {
            self.saved.place(key).remove(key);
        } else {
            self.saved.place(key).insert(key.into(), v);
        }
        Ok(())
    }
    pub fn insist(&mut self, key: &str, v: Val) -> Result<(), String> {
        self.set(key, v)?;
        if key != PRESET && !self.chosen(key) {
            self.saved.named.insert(key.into(), self.get(key));
        }
        Ok(())
    }
    pub fn begin_with(&mut self, preset: &str) {
        (self.saved.preset, self.saved.guess) = (preset.into(), false);
        self.drop_values(|o| !o.presets.is_empty());
    }
    pub fn with_preset(&self, preset: &str) -> Self {
        let mut s = self.clone();
        s.begin_with(preset);
        s
    }
    fn drop_values(&mut self, which: impl Fn(&Opt) -> bool) {
        let c = self.catalog.clone();
        let stays = |k: &String, _: &mut Val| c.get(k).is_some_and(|o| !which(o));
        self.saved.values.retain(stays);
        self.saved.named.retain(stays);
        if let Some(d) = self.saved.devices.get_mut(&self.saved.wheel) {
            d.values.retain(stays);
        }
    }
    pub fn reset(&mut self, what: &str) {
        self.drop_values(|o| what.is_empty() || o.key == what || o.section() == what);
        if what.is_empty() || what == "controls" {
            self.saved.binds.clear();
        }
        if what.is_empty() || what == devices::OWN {
            self.saved.devices.clear();
        }
    }
    pub fn blocked(&self, o: &Opt, m: &Machine) -> Option<&'static str> {
        let lost = (o.part == "3d" && self.flat) || (o.part == "desktop" && m.browser);
        let lost = lost || o.part == "wheel" && !m.can.contains("wheel");
        if lost || self.catalog.hidden.contains(&o.key) {
            return Some("hidden");
        }
        if !o.needs.is_empty() && !m.can.contains(&o.needs) {
            return Some("needs");
        }
        o.when.iter().any(|(k, w)| !w.holds(&self.get(k))).then_some("when")
    }
    pub fn language(&self) -> &str {
        let all = &self.catalog.languages;
        let find = |l: &str| all.iter().find(|a| *a == l).map(|a| &a[..]);
        let own = self.get("game.language");
        find(own.text()).or_else(|| find(system_language())).or(all.first().map(|a| &a[..])).unwrap_or("en")
    }
}
