use crate::files::Workspace;
use crate::{GameInfo, Unsaved, files};
use anyhow::{Context, Result, anyhow, ensure};
use skald_packages::{Packages, moved};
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
    pub art: PathBuf,
    pub info: GameInfo,
    pub packs: Packages,
    pub unsaved: Unsaved,
    pub left_out: Vec<String>,
    pub known: Option<Arc<dyn Any + Send + Sync>>,
}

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
    pub fn reread(&mut self) -> Result<()> {
        let info: GameInfo = self.toml("game.toml")?;
        info.check().context("game.toml")?;
        self.info = info;
        self.packs = Packages::load(&self.root, &self.game, &self.info.packages)?;
        Ok(())
    }
    pub fn with(root: &Workspace, dir: &Path, info: GameInfo) -> Self {
        let packs = Packages { game: dir.into(), ..Default::default() };
        let art = root.join("cache/art");
        let (root, game) = (root.clone(), dir.into());
        Self { root, game, art, info, packs, unsaved: Default::default(), left_out: vec![], known: None }
    }

    pub fn switched_on(&self, part: &str, what: &str) -> Result<()> {
        ensure!(self.packs.switches_on(part), "{}", moved::native(what, part));
        Ok(())
    }
    pub fn raw_or_cooked(&self, rel: &str) -> PathBuf {
        let rest = [self.art.clone(), self.root.engine("assets"), self.root.join("cache/basis")];
        let rest = || rest.iter().map(|d| files::place(d, rel)).find(|p| files::exists(p));
        let found = self.packs.raw(rel).or_else(rest);
        found.unwrap_or_else(|| files::place(&self.root.join("cache/cooked"), rel))
    }
    pub fn text(&self, rel: &str) -> Result<String> {
        let path = self.packs.path(rel)?;
        match self.unsaved.text(rel) {
            Some(t) => Ok(t.to_string()),
            None => Ok(files::read_to_string(path)?),
        }
    }
    pub fn has(&self, rel: &str) -> bool {
        self.packs.path(rel).is_ok_and(|p| self.unsaved.text(rel).is_some() || files::exists(p))
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        let at = self.packs.path(rel)?;
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", at.display()))
    }

    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let mut v = self.unsaved.list(dir, ext, self.packs.list(dir, ext));
        if dir == "scenes" {
            v.retain(|n| !self.left_out.contains(n));
        }
        v
    }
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
    pub fn below(&self, dir: &str, ext: &str) -> Vec<String> {
        let Ok(at) = self.packs.path(dir) else { return vec![] };
        let pack = self.packs.list.iter().find_map(|p| Some((p, at.strip_prefix(&p.dir).ok()?)));
        let v = pack.map_or_else(|| files::walk(&at), |(p, rel)| p.walk(rel)).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(format!("{dir}/{}", p.strip_prefix(&at).ok()?.to_str()?.replace('\\', "/"))))
            .collect();
        self.unsaved.below(dir, ext, v)
    }
    pub fn lamp_pictures(&self) -> BTreeSet<String> {
        let raw = ["png", "ies"].iter().flat_map(|x| self.list("lights", x));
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
