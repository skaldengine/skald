//! Der Ordner eines Spiels: `game.toml` und alle Texte darin, so wie sie auf der Platte oder im Editor stehen.
use crate::files::Workspace;
use crate::{GameInfo, Unsaved, files};
use anyhow::{Context, Result, anyhow, ensure};
use skald_packages::Packages;
use skald_render::ShaderFile;
use std::{
    any::Any,
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, Once},
};

#[derive(Clone)]
pub struct Folder {
    pub root: Workspace,
    pub game: PathBuf,
    /// Aus Skripten erzeugte Quellen, die mehrere Spiele benutzen
    pub art: PathBuf,
    pub info: GameInfo,
    /// Pakete, die `game.toml` nennt
    pub packs: Packages,
    /// Texte, die ein Editor geändert, aber noch nicht gespeichert hat. Sie gehen den Dateien vor
    pub unsaved: Unsaved,
    /// Szenen, die es für `skald build` nicht gibt
    pub left_out: Vec<String>,
    pub known: Option<Arc<dyn Any + Send + Sync>>,
}

/// `game.toml` lesen. Fehlt sie, nennt die Meldung die vorhandenen Spiele.
fn game_info(root: &Workspace, dir: &Path) -> Result<GameInfo> {
    let f = dir.join("game.toml");
    let t = files::read_to_string(&f).map_err(|e| anyhow!("{e}. Available games: {:?}", root.games()))?;
    let info: GameInfo = toml::from_str(&t).with_context(|| f.display().to_string())?;
    let (format, name) = (info.format, f.display());
    let newer = "was written by a newer Skald, get the newest one to open this game";
    ensure!(format <= GameInfo::FORMAT, "{name}: format = {format} {newer}");
    info.check().with_context(|| f.display().to_string())?;
    Ok(info)
}

impl Folder {
    pub fn open(root: &Workspace, game: &str) -> Result<Self> {
        let dir = root.game(game);
        let mut f = Self::with(root, &dir, game_info(root, &dir)?);
        f.packs = Packages::load(root, &dir, &f.info.packages)?;
        static TOLD: Once = Once::new();
        f.info.newer().into_iter().for_each(|why| TOLD.call_once(|| log::warn!("{why}")));
        Ok(f)
    }
    pub fn id(root: &Workspace, game: &str) -> String {
        game_info(root, &root.game(game)).map_or_else(|_| game.into(), |i| i.own(game))
    }
    /// `game.toml` neu lesen, samt den Paketen, die sie nennt
    pub fn reread(&mut self) -> Result<()> {
        let info: GameInfo = self.toml("game.toml")?;
        info.check().context("game.toml")?;
        self.info = info;
        self.packs = Packages::load(&self.root, &self.game, &self.info.packages)?;
        Ok(())
    }
    /// Ohne Pakete
    pub fn with(root: &Workspace, dir: &Path, info: GameInfo) -> Self {
        let packs = Packages { game: dir.into(), ..Default::default() };
        let art = root.join("cache/art");
        let (root, game) = (root.clone(), dir.into());
        Self { root, game, art, info, packs, unsaved: Default::default(), left_out: vec![], known: None }
    }

    /// Eine Quelldatei: im Spiel, in seinen Paketen, in `cache/art`, in `assets`. Im fertigen Spiel liegt sie bei
    /// den aufbereiteten
    pub fn raw_or_cooked(&self, rel: &str) -> PathBuf {
        let rest = [self.art.clone(), self.root.engine("assets"), self.root.join("cache/basis")];
        let rest = || rest.iter().map(|d| files::place(d, rel)).find(|p| files::exists(p));
        let found = self.packs.raw(rel).or_else(rest);
        found.unwrap_or_else(|| files::place(&self.root.join("cache/cooked"), rel))
    }
    /// Text aus dem Spielordner, Fehler nennen die Datei.
    pub fn text(&self, rel: &str) -> Result<String> {
        let path = self.packs.path(rel)?;
        match self.unsaved.text(rel) {
            Some(t) => Ok(t.to_string()),
            None => Ok(files::read_to_string(path)?),
        }
    }
    /// Gibt es diese Datei im Spielordner?
    pub fn has(&self, rel: &str) -> bool {
        self.packs.path(rel).is_ok_and(|p| self.unsaved.text(rel).is_some() || files::exists(p))
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        let at = self.packs.path(rel)?;
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", at.display()))
    }

    /// Namen aller Dateien mit dieser Endung in einem Ordner des Spiels.
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let mut v = self.unsaved.list(dir, ext, self.packs.list(dir, ext));
        if dir == "scenes" {
            v.retain(|n| !self.left_out.contains(n));
        }
        v
    }
    /// Eigene Shader des Spiels und seiner Pakete, mit dem Text aus dem Editor. Gleichnamige des Spiels gehen vor
    pub fn shaders(&self) -> Vec<ShaderFile> {
        let one = |name: String| {
            let rel = format!("shaders/{name}.slang");
            let path = self.packs.path(&rel).inspect_err(|e| log::warn!("{e}")).ok()?;
            let pack = self.packs.list.iter().find(|p| path.starts_with(&p.dir));
            let label = pack.map_or(rel.clone(), |p| format!("packages/{}/{rel}", p.info.name));
            Some(ShaderFile { name, path, label, text: self.unsaved.text(&rel), on: Default::default() })
        };
        self.list("shaders", "slang").into_iter().filter_map(one).collect()
    }
    /// Dateien mit dieser Endung in einem Ordner des Spiels und allen darunter, mit ganzem Pfad ab dem Spielordner.
    /// Nach diesem Pfad sortiert, auf jedem System gleich, lose und aus Paketen.
    pub fn below(&self, dir: &str, ext: &str) -> Vec<String> {
        // Teile einer Szene aus einem Paket liegen neben ihr
        let Ok(at) = self.packs.path(dir) else { return vec![] };
        let v = files::walk(&at).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(format!("{dir}/{}", p.strip_prefix(&at).ok()?.to_str()?.replace('\\', "/"))))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_with_an_id_keeps_its_saves_under_it() {
        let d = std::env::temp_dir().join(format!("skald_id_{}", std::process::id()));
        let root = Workspace::shared("engine", &d);
        let of = |name: &str, id: &str| {
            let dir = d.join("games").join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("game.toml"), format!("title = \"T\"\nstart = \"s\"\n{id}")).unwrap();
            Folder::id(&root, name)
        };
        assert_eq!(of("old", ""), "old");
        assert_eq!(of("new", "id = \"new-k3x9wq2a\""), "new-k3x9wq2a");
        of("wrong", "id = \"../else\"");
        let e = format!("{:#}", Folder::open(&root, "wrong").err().unwrap());
        assert!(e.contains("game.toml") && e.contains("names a folder"), "{e}");
        std::fs::remove_dir_all(d).unwrap();
    }
}
