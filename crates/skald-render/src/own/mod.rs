//! Shader, die ein Spiel selbst mitbringt: lesen, prüfen und in die der Engine einsetzen.
//!
//! Das Spiel schreibt Funktionen (`surface`, `move`, `particle` …) und nennt seine Werte in `struct Values`. Daraus entstehen
//! hier Quelltexte, in denen ein `switch` über alle Shader des Spiels steht, und Zwillinge der Shader der Engine, die ihn
//! benutzen. So läuft dieselbe Funktion im Bild, in Spiegelungen und im Licht der Umgebung. Spiele ohne eigene Shader
//! bekommen keinen Zwilling und zahlen nichts. Die Begründung steht in docs/en/shaders.md.
mod given;
mod look;
mod parse;
mod prove;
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
pub use step::{CellAnswer, CellAnswers, ComputeDesc, MOST_ASKED, ScreenAt, ScreenDesc, ScreenView};
pub use stock::Stock;
pub(crate) use stock::{OwnMat, Owned};
pub(crate) use table::{Rows, Table, flags};

use anyhow::{Result, anyhow, ensure};
use parse::{Head, read};
use skald_gpu::{OWN, Own, vk};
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
    /// Name → was an ihm kaputt ist. Diese fehlen in `shaders`, und an ihrer Stelle zeichnet die Engine
    faults: BTreeMap<String, String>,
}

/// Einstiege eines Shaders für ein Bild in 2D, sie stehen in shaders/flat_paint.slang
pub(crate) const EFFECT: [(&str, vk::ShaderStageFlags); 2] =
    [("vs", vk::ShaderStageFlags::VERTEX), ("fs", vk::ShaderStageFlags::FRAGMENT)];
/// Zeichnet er ein Bild in 2D? Alle anderen Dateien werden eingebunden oder sind für 3D
pub(crate) fn is_effect(text: &str) -> bool {
    text.contains("void effect(")
}

impl OwnShader {
    /// `None`: für 2D oder zum Einbinden
    fn read(f: &ShaderFile, text: &str) -> Result<Option<Self>> {
        let Head { does, values } = read(text)?;
        if !does.any() {
            return Ok(None);
        }
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
        ensure!(f.name.chars().all(plain), "rename the file, the name of a shader may only have letters, digits and _");
        Ok(Some(Self { name: f.name.clone(), label: f.label.clone(), values, does, text: text.into() }))
    }
}
impl Shelf {
    /// Dateien lesen und sortieren: Was keine der bekannten Funktionen hat, ist für 2D oder wird eingebunden. Kaputte
    /// halten hier niemanden auf, das entscheidet, wer danach [`Self::prove`], [`Self::sound`] oder [`Self::newly`] ruft
    pub fn load(files: &[ShaderFile]) -> Self {
        let (mut texts, mut lost) = (vec![], vec![]);
        for f in files {
            match skald_files::read_to_string(&f.path) {
                Ok(t) => texts.push((f.clone(), t)),
                Err(e) => lost.push((&f.name, format!("{} cannot be read, save it as UTF-8 text: {e:#}", f.label))),
            }
        }
        let mut s = Self::read(texts);
        lost.into_iter().for_each(|(name, why)| s.set_aside(name, why));
        s
    }
    pub(crate) fn read(all: Vec<(ShaderFile, String)>) -> Self {
        let mut s = Self::default();
        for (f, t) in all {
            let t = t.trim_start_matches('\u{feff}').replace("\r\n", "\n");
            let file = format!("{}.slang", f.name);
            let new = OwnShader::read(&f, &t);
            s.files.insert(file.clone(), f.path);
            s.sources.insert(file, (t, f.label.clone()));
            match new {
                Ok(new) => s.shaders.extend(new),
                Err(e) => s.set_aside(&f.name, format!("{}: {e:#}", f.label)),
            }
        }
        s.shaders.sort_by(|a, b| a.name.cmp(&b.name));
        s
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
            if let Some(why) = self.faults.get(name) {
                return anyhow!("{why}");
            }
            if let Some((_, label)) = self.sources.get(&format!("{name}.slang")) {
                return anyhow!(
                    "{label} has none of the functions the engine calls: surface, move, hole, decal, water, particle, \
                     ribbon, cell, speck, screen or light. Look at their spelling and at what they return, `skald docs \
                     shaders` lists them"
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
    /// Name einer Datei des Spiels für [`skald_gpu::Pipelines`]
    pub(crate) fn file(name: &str) -> String {
        format!("{OWN}{name}.slang")
    }
}
