//! Was sich einstellen lässt: die Listen in `options/`, dazu `settings.toml` im Spielordner mit eigenen Optionen.
use super::{Pick, Val};
use crate::{Folder, input::Actions, words::Words};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_packages::Packages;
use skald_render::PRESETS;
use std::collections::BTreeMap;

const BUILTIN: [&str; 6] = [
    include_str!("options/graphics.toml"),
    include_str!("options/picture.toml"),
    include_str!("options/display.toml"),
    include_str!("options/controls.toml"),
    include_str!("options/sound.toml"),
    include_str!("options/access.toml"),
];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Opt {
    /// `abschnitt.name`
    pub key: String,
    pub label: Words,
    pub help: Words,
    /// Abschnitt im Menü, wenn er nicht vorn im Schlüssel steht
    pub group: String,
    pub default: Val,
    /// Auswahl aus festen Werten und wie sie heißen
    pub values: Vec<String>,
    pub names: BTreeMap<String, Words>,
    /// Auswahl aus einer Liste, die erst das Programm kennt, z. B. `monitors`
    pub source: String,
    /// Regler von, bis
    pub range: Option<[f64; 2]>,
    pub step: f64,
    pub unit: String,
    /// Was statt der Null dasteht
    pub zero: Words,
    /// Vor positiven Werten steht ein Plus
    pub sign: bool,
    /// Wert je Qualitätsstufe
    pub presets: Vec<Val>,
    /// Wert für Aufnahmen ohne Spieler, wenn es nicht `default` ist
    pub plain: Option<Val>,
    /// Belastung von Grafikkarte und Grafikspeicher, 0 bis 3
    pub gpu: u8,
    pub memory: u8,
    /// Gemessene Zeit je Wert in Millisekunden, im Vergleich zum kleinsten
    pub ms: BTreeMap<String, f32>,
    /// Nur benutzbar, wenn andere Optionen so stehen
    pub when: BTreeMap<String, When>,
    /// Nur benutzbar, wenn das Gerät es kann, z. B. `hdr`
    pub needs: String,
    /// `confirm`: gilt erst, wenn der Spieler es bestätigt
    pub apply: String,
    /// Vorschau im Menü
    pub preview: String,
    /// Bewirkt nur etwas, wenn das Spiel es auswertet
    pub asked: bool,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum When {
    One(Val),
    Any(Vec<Val>),
}
impl When {
    pub fn holds(&self, v: &Val) -> bool {
        match self {
            Self::One(x) => x == v,
            Self::Any(l) => l.contains(v),
        }
    }
}
impl Opt {
    pub fn kind(&self) -> &'static str {
        match self {
            _ if self.range.is_some() => "slider",
            _ if !self.values.is_empty() || !self.source.is_empty() => "choice",
            Self { default: Val::Bool(_), .. } => "toggle",
            _ => "text",
        }
    }
    pub fn section(&self) -> &str {
        if self.group.is_empty() { self.key.split('.').next().unwrap_or("") } else { &self.group }
    }
    /// Passt der Wert? Rückgabe: der Wert in seiner Form oder ein Satz, was erlaubt ist
    pub fn fit(&self, v: Val) -> Result<Val, String> {
        let k = &self.key;
        let [a, b] = self.range.unwrap_or_default();
        match (self.kind(), v) {
            ("slider", Val::Num(n)) if n.is_finite() => {
                let step = if self.step > 0.0 { self.step } else { 1.0 };
                // Auf die Raste, ohne Rest wie 0.30000000000000004
                let n = a + ((n.clamp(a, b) - a) / step).round() * step;
                Ok(Val::Num((n.min(b) * 1e4).round() / 1e4))
            }
            ("slider", v) => Err(format!("'{k}' is a number from {a} to {b}, not '{v}'")),
            ("toggle", Val::Bool(b)) => Ok(Val::Bool(b)),
            ("toggle", v) => Err(format!("'{k}' is true or false, not '{v}'")),
            (_, v) => {
                // Hier sind auch „an“, „aus“ und Zahlen Namen
                let t = match v {
                    Val::Bool(b) => if b { "on" } else { "off" }.into(),
                    v => v.to_string(),
                };
                if !self.values.is_empty() && !self.values.contains(&t) {
                    return Err(format!("'{k}' cannot be '{t}'. Allowed: {}", self.values.join(", ")));
                }
                Ok(Val::Text(t))
            }
        }
    }
    fn check(&self) -> Result<()> {
        let k = &self.key;
        let shape = k.split_once('.').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty());
        ensure!(shape, "Option '{k}': the key has the form group.name");
        if let Some([a, b]) = self.range {
            ensure!(a <= b, "Option '{k}': range = [{a}, {b}] starts with the smaller number");
        }
        for v in self.presets.iter().chain([&self.default]).chain(&self.plain) {
            let f = self.fit(v.clone()).map_err(anyhow::Error::msg)?;
            ensure!(f == *v, "Option '{k}': {v} is not on the scale");
        }
        ensure!(self.presets.is_empty() || self.presets.len() == 5, "Option '{k}': presets needs five values");
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    group: Vec<Section>,
    #[serde(default)]
    option: Vec<Opt>,
    /// Andere Vorgaben für eingebaute Optionen
    #[serde(default)]
    defaults: BTreeMap<String, Val>,
    /// Was eine Stufe in diesem Spiel anders einstellt: `[presets.high]`
    #[serde(default)]
    presets: BTreeMap<String, BTreeMap<String, Val>>,
    /// Diese Optionen gibt es im Spiel nicht
    #[serde(default)]
    hide: Vec<String>,
    /// Diese wertet das Spiel selbst aus, siehe [`Opt::asked`]
    #[serde(default, rename = "use")]
    uses: Vec<String>,
    /// Sprachen des Spiels
    #[serde(default)]
    languages: Vec<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Section {
    pub name: String,
    pub label: Words,
}

/// Alle Optionen eines Spiels
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub list: Vec<Opt>,
    pub groups: Vec<Section>,
    pub languages: Vec<String>,
    /// Ausgeblendet, aber weiter mit ihrer Vorgabe lesbar
    pub hidden: Vec<String>,
    brought: Brought,
}
#[derive(Clone, Debug, Default)]
struct Brought {
    groups: Vec<String>,
    options: Vec<String>,
}
impl Catalog {
    pub fn builtin() -> Self {
        let mut c = Self::default();
        BUILTIN.iter().for_each(|t| c.add(t).expect("options/*.toml"));
        c.languages = vec!["en".into(), "de".into()];
        c.hidden = c.list.iter().filter(|o| o.asked).map(|o| o.key.clone()).collect();
        c
    }
    pub fn of(a: &Folder) -> Result<Self> {
        let mut c = Self::builtin();
        if !a.info.languages.is_empty() {
            c.languages = a.info.languages.clone();
        }
        if talks(a) {
            c.hidden.retain(|k| !["sound.microphone", "sound.voice"].contains(&&k[..]));
        }
        c.add_packages(&a.packs)?;
        if a.has("settings.toml") {
            let at = || format!("error in {}", a.game.join("settings.toml").display());
            c.add(&a.text("settings.toml")?).with_context(at)?;
        }
        Ok(c)
    }
    pub(super) fn add_packages(&mut self, packs: &Packages) -> Result<()> {
        for (at, text) in packs.layers("settings.toml")? {
            self.add_package(&text).with_context(|| format!("error in {}", at.display()))?;
        }
        Ok(())
    }
    fn add_package(&mut self, text: &str) -> Result<()> {
        let f: File = toml::from_str(text)?;
        ensure!(f.languages.is_empty(), "a package cannot set languages, that is for game.toml. Leave it out");
        self.add(text)?;
        self.brought.groups.extend(f.group.into_iter().map(|g| g.name));
        self.brought.options.extend(f.option.into_iter().map(|o| o.key));
        Ok(())
    }
    pub(super) fn add(&mut self, text: &str) -> Result<()> {
        let f: File = toml::from_str(text)?;
        for g in f.group {
            let old = self.groups.iter_mut().find(|o| o.name == g.name && self.brought.groups.contains(&o.name));
            match old {
                Some(old) => *old = g,
                None => self.groups.push(g),
            }
        }
        for o in f.option {
            o.check()?;
            let old = self.list.iter().position(|x| x.key == o.key);
            ensure!(old.is_none() || self.brought.options.contains(&o.key), "The option '{}' already exists", o.key);
            let g = o.section();
            ensure!(self.groups.iter().any(|x| x.name == g), "Option '{}': there is no [[group]] named '{g}'", o.key);
            match old {
                Some(i) => self.list[i] = o,
                None => self.list.push(o),
            }
        }
        for (k, v) in f.defaults {
            let o = self.list.iter_mut().find(|o| o.key == k).with_context(|| unknown(&k))?;
            o.default = o.fit(v).map_err(anyhow::Error::msg)?;
        }
        for (name, own) in f.presets {
            let at = PRESETS.iter().position(|p| *p == name);
            let at = at.with_context(|| format!("There is no quality '{name}', only {}", PRESETS.join(", ")))?;
            for (k, v) in own {
                let o = self.list.iter_mut().find(|o| o.key == k).with_context(|| unknown(&k))?;
                let v = o.fit(v).map_err(anyhow::Error::msg)?;
                let wrong = || format!("'{k}' does not belong to a quality. Its default goes to [defaults]");
                *o.presets.get_mut(at).with_context(wrong)? = v;
            }
        }
        for k in f.hide.iter().chain(&f.uses) {
            ensure!(self.get(k).is_some(), unknown(k));
        }
        self.hidden.retain(|k| !f.uses.contains(k));
        self.hidden.extend(f.hide);
        if !f.languages.is_empty() {
            self.languages = f.languages;
        }
        Ok(())
    }
    /// Zu jeder Handlung, die gehalten wird, die Wahl zwischen Halten und Umschalten
    pub(super) fn add_holds(&mut self, acts: &Actions) {
        let two = |en: &str, de: &str| Pick::both("", en, de).label;
        for a in acts.list.iter().filter(|a| a.hold && !a.fixed && !a.off) {
            let names = [("hold", two("Hold", "Halten")), ("toggle", two("Toggle", "Umschalten"))];
            self.list.push(Opt {
                key: format!("controls.hold_{}", a.name),
                label: a.label.clone(),
                help: two(
                    "Hold the key, or press it once to start and once more to stop.",
                    "Die Taste halten, oder einmal zum Beginnen und noch einmal zum Beenden drücken.",
                ),
                values: vec!["hold".into(), "toggle".into()],
                names: names.map(|(k, w)| (k.to_string(), w)).into(),
                default: "hold".into(),
                ..Default::default()
            });
        }
    }
    pub fn get(&self, key: &str) -> Option<&Opt> {
        self.list.iter().find(|o| o.key == key)
    }
}
/// Können die Spieler miteinander reden? Dann brauchen sie die Optionen dazu
fn talks(a: &Folder) -> bool {
    let t = a.has("net.toml").then(|| a.text("net.toml").ok()).flatten();
    t.and_then(|t| toml::from_str::<toml::Table>(&t).ok()).is_some_and(|t| t.contains_key("voice"))
}
pub(super) fn unknown(k: &str) -> String {
    format!("There is no option '{k}'. `skald settings` lists all of them")
}
