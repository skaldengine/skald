//! Shader, die ein Spiel mitbringt. Seine Dateien heißen hier `own/<datei>` und verdecken deshalb nie eine der Engine.
//! Dazu kommen Quelltexte, die erst beim Start entstehen, und die Fassungen, die für Shader der Engine einspringen.
//! Ohne eigene Shader ist alles davon leer, und jede Pipeline bleibt genau die der Engine.
use super::{Pipelines, ShaderPaths, shader::entries};
use anyhow::{Context, Result, ensure};
use ash::vk;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    sync::Arc,
};

/// Vor den Namen der Dateien des Spiels
pub const OWN: &str = "own/";

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Own {
    /// Name der Datei → wo sie liegt
    pub files: BTreeMap<String, PathBuf>,
    /// Name → erzeugter Quelltext
    pub made: BTreeMap<String, String>,
    /// Datei der Engine, oder `datei:einstieg` → was stattdessen übersetzt wird
    pub twins: BTreeMap<String, String>,
}
impl Own {
    /// Ordner der erzeugten Quelltexte: Er heißt nach ihrem Inhalt, so stört eine Fassung die andere nicht
    fn dir(&self) -> String {
        let mut h = DefaultHasher::new();
        self.made.hash(&mut h);
        format!("own_{:016x}", h.finish())
    }
}

impl Pipelines {
    /// Ab jetzt gelten diese Shader des Spiels. Rückgabe: die bisherigen, falls die neuen nicht taugen
    pub fn set_own(&mut self, own: Own) -> Arc<Own> {
        std::mem::replace(&mut self.make.paths.own, Arc::new(own))
    }
    /// Zurück zu den Shadern aus [`Self::set_own`]
    pub fn restore_own(&mut self, own: Arc<Own>) {
        self.make.paths.own = own;
    }
    pub fn own(&self) -> &Own {
        &self.make.paths.own
    }
    /// Ordner und Übersetzer, um eigene Shader zu prüfen, bevor sie gelten
    pub fn paths(&self) -> &ShaderPaths {
        &self.make.paths
    }
}
impl ShaderPaths {
    /// Was für diesen Einstieg wirklich übersetzt wird
    pub(super) fn real<'a>(&'a self, file: &'a str, entry: &str) -> &'a str {
        let t = &self.own.twins;
        if t.is_empty() {
            return file;
        }
        t.get(&format!("{file}:{entry}")).or_else(|| t.get(file)).map_or(file, |s| s)
    }
    /// Gehört zu Shadern, die das Spiel nicht mehr hat: Ihre Pipelines bleiben, wie sie sind
    pub(super) fn gone(&self, file: &str) -> bool {
        if let Some(n) = file.strip_prefix(OWN) {
            return !self.own.files.contains_key(n);
        }
        file.starts_with("own_") && !self.own.made.contains_key(file) && !skald_files::exists(self.src.join(file))
    }
    /// Alles übersetzen, was in diesem erzeugten Quelltext beginnt. Ohne Grafikkarte, für `skald check` und bevor neue
    /// Shader des Spiels gelten
    pub fn prove(&self, file: &str) -> Result<()> {
        let (list, hash) = (entries(&self.text(file)?), self.source_hash(file)?);
        ensure!(!list.is_empty(), "{file} has no entry point");
        list.iter().try_for_each(|(stage, e)| self.code(file, e, *stage, hash).map(drop))
    }
    /// Dasselbe, wenn die Einstiege in einer eingebundenen Datei stehen
    pub fn prove_as(&self, file: &str, list: &[(&str, vk::ShaderStageFlags)]) -> Result<()> {
        let hash = self.source_hash(file)?;
        list.iter().try_for_each(|(e, stage)| self.code(file, e, *stage, hash).map(drop))
    }
    /// Erzeugte Quelltexte für den Übersetzer auf die Platte legen. Rückgabe: ihr Ordner
    pub(super) fn unpack(&self) -> Result<PathBuf> {
        let dir = self.spirv.join(self.own.dir());
        std::fs::create_dir_all(&dir)?;
        for (name, text) in &self.own.made {
            let to = dir.join(name);
            if to.exists() {
                continue;
            }
            // Mehrere Übersetzer laufen zugleich, keiner darf eine halbe Datei sehen
            let tmp = to.with_extension(format!("{}-{:?}.tmp", std::process::id(), std::thread::current().id()));
            std::fs::write(&tmp, text).with_context(|| format!("{} cannot be written", tmp.display()))?;
            if std::fs::rename(&tmp, &to).is_err() {
                std::fs::remove_file(&tmp).ok();
            }
        }
        Ok(dir)
    }
}
