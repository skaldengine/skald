//! Der Ordner eines Spiels: `game.toml` und alle Texte darin, so wie sie auf der Platte oder im Editor stehen.
use crate::{GameInfo, Unsaved, files};
use anyhow::{Context, Result, anyhow};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Folder {
    /// Enthält `games/`, `shaders/` und `cache/`
    pub root: PathBuf,
    pub game: PathBuf,
    /// Aus Skripten erzeugte Quellen, die mehrere Spiele benutzen
    pub art: PathBuf,
    pub info: GameInfo,
    /// Texte, die ein Editor geändert, aber noch nicht gespeichert hat. Sie gehen den Dateien vor
    pub unsaved: Unsaved,
}

/// `game.toml` lesen. Fehlt sie, nennt die Meldung die vorhandenen Spiele.
fn game_info(root: &Path, dir: &Path) -> Result<GameInfo> {
    let f = dir.join("game.toml");
    let t = files::read_to_string(&f).map_err(|e| {
        let have: Vec<_> = std::fs::read_dir(root.join("games"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        anyhow!("{e}. Available games: {have:?}")
    })?;
    toml::from_str(&t).with_context(|| f.display().to_string())
}

impl Folder {
    pub fn open(root: &Path, game: &str) -> Result<Self> {
        let dir = root.join("games").join(game);
        Ok(Self::with(root, &dir, game_info(root, &dir)?))
    }
    pub fn with(root: &Path, dir: &Path, info: GameInfo) -> Self {
        Self { root: root.into(), game: dir.into(), art: root.join("cache/art"), info, unsaved: Default::default() }
    }

    /// Eine Quelldatei: im Spiel, in `cache/art`, in `assets`. Im fertigen Spiel liegt sie bei den aufbereiteten
    pub fn raw_or_cooked(&self, rel: &str) -> PathBuf {
        let own = [self.game.clone(), self.art.clone(), self.root.join("assets"), self.root.join("cache/basis")];
        let found = own.into_iter().map(|d| d.join(rel)).find(|p| files::exists(p));
        found.unwrap_or_else(|| self.root.join("cache/cooked").join(rel))
    }
    /// Text aus dem Spielordner, Fehler nennen die Datei.
    pub fn text(&self, rel: &str) -> Result<String> {
        match self.unsaved.text(rel) {
            Some(t) => Ok(t.to_string()),
            None => Ok(files::read_to_string(self.game.join(rel))?),
        }
    }
    /// Gibt es diese Datei im Spielordner?
    pub fn has(&self, rel: &str) -> bool {
        self.unsaved.text(rel).is_some() || files::exists(self.game.join(rel))
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", self.game.join(rel).display()))
    }

    /// Namen aller Dateien mit dieser Endung in einem Ordner des Spiels.
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let v = files::list(self.game.join(dir)).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
            .collect();
        self.unsaved.list(dir, ext, v)
    }
    /// Dateien mit dieser Endung in einem Ordner des Spiels und allen darunter, mit ganzem Pfad ab dem Spielordner.
    /// Nach diesem Pfad sortiert, auf jedem System gleich, lose und aus Paketen.
    pub fn below(&self, dir: &str, ext: &str) -> Vec<String> {
        let v = files::walk(self.game.join(dir)).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.strip_prefix(&self.game).ok()?.to_str()?.replace('\\', "/")))
            .collect();
        self.unsaved.below(dir, ext, v)
    }
    /// Namen aller Bilder und Profile in `lights/`, im fertigen Spiel aller aufbereiteten
    pub fn lamp_pictures(&self) -> BTreeSet<String> {
        let raw = ["png", "ies"].iter().flat_map(|x| self.list("lights", x));
        // Neben den Rohdateien liegen im Cache auch die Bilder anderer Spiele
        let done = if self.art.exists() { vec![] } else { files::list(self.root.join("cache/cooked")) }.into_iter();
        let done = done.filter_map(|p| Some(p.file_name()?.to_str()?.strip_suffix(".lamp.skt")?.to_string()));
        raw.chain(done).collect()
    }
}
