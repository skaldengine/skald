//! Shader, die ein Spiel selbst mitbringt: lesen, prüfen und in die der Engine einsetzen.
//!
//! Das Spiel schreibt Funktionen (`surface`, `move`, `particle` …) und nennt seine Werte in `struct Values`. Daraus entstehen
//! hier Quelltexte, in denen ein `switch` über alle Shader des Spiels steht, und Zwillinge der Shader der Engine, die ihn
//! benutzen. So läuft dieselbe Funktion im Bild, in Spiegelungen und im Licht der Umgebung. Spiele ohne eigene Shader
//! bekommen keinen Zwilling und zahlen nichts. Die Begründung steht in docs/en/shaders.md.
mod given;
mod look;
mod parse;
mod step;
mod stock;
mod table;
#[cfg(test)]
mod tests;
mod text;

pub(crate) use given::names;
pub use given::{Given, Shade};
pub use look::{Hook, OwnLook};
pub use parse::{Does, Kind, OwnValue};
pub(crate) use step::Grids;
pub use step::{ComputeDesc, ScreenAt, ScreenDesc, ScreenView};
pub use stock::Stock;
pub(crate) use stock::{OwnMat, Owned};
pub(crate) use table::{Rows, Table, flags};

use anyhow::{Context, Result, anyhow, ensure};
use parse::{Head, read};
use skald_gpu::{OWN, Own, ShaderPaths, vk};
use std::{collections::BTreeMap, path::PathBuf};

/// Eine Shader-Datei des Spiels oder eines seiner Pakete
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderFile {
    /// Ohne Endung
    pub name: String,
    pub path: PathBuf,
    /// Wie Meldungen sie nennen, z. B. `shaders/frost.slang`
    pub label: String,
}
/// Ein Shader für 3D
#[derive(Clone, Debug, PartialEq)]
pub struct OwnShader {
    pub name: String,
    pub label: String,
    pub values: Vec<OwnValue>,
    pub does: Does,
    text: String,
}
/// Alle Shader eines Spiels, nach Namen sortiert. Ihre Nummer auf der Karte ist ihr Platz plus eins
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelf {
    pub shaders: Vec<OwnShader>,
    /// Für 2D und alle, die eingebunden werden
    files: BTreeMap<String, PathBuf>,
    /// Name → Quelltext und Bezeichnung, zum Einbinden
    sources: BTreeMap<String, (String, String)>,
}

/// Diese Datei prüft alles, was ein Spiel mitbringt, mit einem einzigen kleinen Rechenschritt
const CHECK: &str = "own_check.slang";

/// Einstiege eines Shaders für ein Bild in 2D, sie stehen in shaders/flat_paint.slang
pub(crate) const EFFECT: [(&str, vk::ShaderStageFlags); 2] =
    [("vs", vk::ShaderStageFlags::VERTEX), ("fs", vk::ShaderStageFlags::FRAGMENT)];
/// Zeichnet er ein Bild in 2D? Alle anderen Dateien werden eingebunden oder sind für 3D
pub(crate) fn is_effect(text: &str) -> bool {
    text.contains("void effect(")
}

impl Shelf {
    /// Dateien lesen und sortieren: Was keine der bekannten Funktionen hat, ist für 2D oder wird eingebunden
    pub fn load(files: &[ShaderFile]) -> Result<Self> {
        let texts = files.iter().map(|f| Ok((f.clone(), skald_files::read_to_string(&f.path)?)));
        Self::read(texts.collect::<Result<_>>()?)
    }
    pub(crate) fn read(all: Vec<(ShaderFile, String)>) -> Result<Self> {
        let mut s = Self::default();
        for (f, t) in all {
            let t = t.trim_start_matches('\u{feff}').replace("\r\n", "\n");
            let file = format!("{}.slang", f.name);
            let Head { does, values } = read(&t).with_context(|| f.label.clone())?;
            if does.any() {
                let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
                ensure!(
                    f.name.chars().all(plain),
                    "{}: rename the file, the name of a shader may only have letters, digits and _",
                    f.label
                );
                let (name, label) = (f.name.clone(), f.label.clone());
                s.shaders.push(OwnShader { name, label, values, does, text: t.clone() });
            }
            s.files.insert(file.clone(), f.path);
            s.sources.insert(file, (t, f.label));
        }
        s.shaders.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(s)
    }
    /// Hat das Spiel Shader für 3D?
    pub fn is_solid(&self) -> bool {
        !self.shaders.is_empty()
    }
    /// Nummer auf der Karte und der Shader selbst
    pub fn find(&self, name: &str) -> Option<(u32, &OwnShader)> {
        let k = self.shaders.binary_search_by(|s| s.name.as_str().cmp(name)).ok()?;
        Some((k as u32 + 1, &self.shaders[k]))
    }
    pub fn get(&self, name: &str) -> Result<(u32, &OwnShader)> {
        self.find(name).ok_or_else(|| {
            if let Some((_, label)) = self.sources.get(&format!("{name}.slang")) {
                return anyhow!(
                    "{label} has none of the functions the engine calls: surface, move, hole, decal, water, particle, \
                     ribbon, cell or screen. Look at their spelling and at what they return, `skald docs shaders` lists them"
                );
            }
            let all: Vec<_> = self.shaders.iter().map(|s| s.name.as_str()).collect();
            anyhow!(
                "there is no shader '{name}'. Write shaders/{name}.slang, `skald docs shaders` shows how. This game \
                 has: {}",
                if all.is_empty() { "none".into() } else { all.join(", ") }
            )
        })
    }
    /// Was die Pipelines davon wissen müssen
    pub fn own(&self) -> Result<Own> {
        let mut own = Own { files: self.files.clone(), ..Default::default() };
        if self.is_solid() {
            text::make(self, &mut own)?;
        }
        Ok(own)
    }
    /// Alles übersetzen, ohne Grafikkarte: Fehler nennen Datei und Zeile des Spiels
    pub fn prove(&self, paths: &ShaderPaths) -> Result<()> {
        let flat = || self.sources.iter().filter(|(_, (text, _))| is_effect(text));
        if !self.is_solid() && flat().next().is_none() {
            return Ok(());
        }
        let paths = ShaderPaths { own: std::sync::Arc::new(self.own()?), ..paths.clone() };
        for (file, (_, label)) in flat() {
            paths.prove_as(&format!("{OWN}{file}"), &EFFECT).with_context(|| label.clone())?;
        }
        if !self.is_solid() {
            return Ok(());
        }
        paths.prove(CHECK).map_err(|e| {
            let text = format!("{e:#}");
            // Gemeint ist die Datei des Spiels, nicht der Schritt, der sie prüft
            let bare = text.strip_prefix(CHECK).and_then(|t| t.split_once("]\n")).map_or(&*text, |t| t.1);
            anyhow!("{}", bare.trim())
        })
    }
    /// Name einer Datei des Spiels für [`skald_gpu::Pipelines`]
    pub(crate) fn file(name: &str) -> String {
        format!("{OWN}{name}.slang")
    }
}
