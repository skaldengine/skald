use crate::{
    Lock, Locked, NAMES, Package, Packages, Wish, files, lock,
    source::{Asked, At, Origin},
    valid_name,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeMap,
    env, fmt,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Debug)]
pub struct Places {
    pub root: PathBuf,
    pub game: PathBuf,
    pub store: Option<PathBuf>,
}

pub fn shared() -> Option<PathBuf> {
    let set = |name: &str| env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let root = if cfg!(windows) {
        set("LOCALAPPDATA")?.join("Skald")
    } else if cfg!(target_os = "macos") {
        env::home_dir()?.join("Library/Caches/Skald")
    } else {
        set("XDG_CACHE_HOME").or_else(|| Some(env::home_dir()?.join(".cache")))?.join("skald")
    };
    Some(root.join("packages"))
}

impl Places {
    pub fn new(root: &Path, game: &Path) -> Self {
        Self { root: root.into(), game: game.into(), store: shared() }
    }
    pub fn homes(&self) -> Vec<PathBuf> {
        let mut homes = vec![self.game.join("packages"), self.root.join("packages")];
        homes.dedup();
        homes
    }
    pub fn lock(&self) -> Result<Lock> {
        let file = self.game.join(lock::FILE);
        if !files::exists(&file) {
            return Ok(Lock::default());
        }
        Lock::parse(&files::read_to_string(&file)?)
    }
    pub fn own(&self, name: &str) -> Option<PathBuf> {
        let mut dirs = self.homes().into_iter().map(|h| h.join(name));
        dirs.find(|d| files::exists(d.join("package.toml")))
    }
    pub fn kept(&self, locked: &Locked) -> Option<PathBuf> {
        let dir = self.store.as_ref()?.join(locked.folder()?);
        files::exists(dir.join("package.toml")).then_some(dir)
    }
    pub fn named(&self, name: &str, path: &str) -> Result<Package> {
        let dir = straight(&self.game.join(path));
        ensure!(
            files::exists(dir.join("package.toml")),
            "there is no package.toml in {}, which game.toml names for {name}",
            dir.display()
        );
        Package::open(&dir, name)
    }
    fn find(&self, name: &str, asked: Option<&Asked>, lock: &Lock) -> Result<Package> {
        ensure!(valid_name(name), "'{name}' cannot be a package. {NAMES}");
        if let Some(dir) = self.own(name) {
            return Package::read(&dir);
        }
        if let Some(Asked::Folder(path)) = asked {
            return self.named(name, path);
        }
        let locked = lock.get(name).filter(|l| l.from != Origin::Folder);
        if let Some((locked, asked)) = locked.zip(asked)
            && !locked.answers(asked)
        {
            bail!("packages.lock has {name} {locked}, which is not what game.toml says now. Run 'skald package fetch'");
        }
        let Some((locked, dir)) = locked.and_then(|l| Some((l, self.kept(l)?))) else {
            let place = self.game.join("packages").join(name);
            bail!("the package '{name}' is missing. Run 'skald package fetch', or put it into {}", place.display());
        };
        Ok(Package { locked: Some(locked.clone()), ..Package::open(&dir, name)? })
    }
}

impl Packages {
    pub fn load(root: &Path, game: &Path, wanted: &BTreeMap<String, Asked>) -> Result<Self> {
        if wanted.is_empty() {
            return Ok(Self { game: game.into(), ..Self::default() });
        }
        let places = Places::new(root, game);
        Self::take(&places, wanted, &places.lock()?)
    }
    pub fn take(places: &Places, wanted: &BTreeMap<String, Asked>, lock: &Lock) -> Result<Self> {
        let mut list: Vec<Package> = vec![];
        let mut open: Vec<(String, Option<Wish>, String)> =
            wanted.iter().map(|(n, a)| (n.clone(), a.wish().cloned(), "game.toml".into())).collect();
        let mut k = 0;
        while k < open.len() {
            let (name, wish, by) = open[k].clone();
            k += 1;
            let i = match list.iter().position(|p| p.info.name == name) {
                Some(i) => i,
                None => {
                    let p = places.find(&name, wanted.get(&name), lock);
                    let p = p.with_context(|| format!("{by} needs '{name}'"))?;
                    p.info.suits()?;
                    for (n, w) in p.info.needs.iter().filter(|n| n.0 != "skald") {
                        open.push((n.clone(), Some(w.clone()), format!("the package '{name}'")));
                    }
                    list.push(p);
                    list.len() - 1
                }
            };
            let (have, dir) = (list[i].info.version, list[i].dir.display());
            let Some(wish) = wish.filter(|w| !w.takes(have)) else { continue };
            let help = if list[i].locked.is_some() { ". Run 'skald package fetch'" } else { "" };
            bail!("{by} needs '{name}' {wish}, but {dir} is {have}{help}");
        }
        Ok(Self { game: places.game.clone(), list: Arc::new(list), stage: None })
    }
}
impl Package {
    pub fn open(dir: &Path, name: &str) -> Result<Self> {
        let package = Self::at(dir)?;
        let (file, own) = (dir.join("package.toml"), &package.info.name);
        ensure!(own == name, "{}: the name is '{own}', but '{name}' is asked for", file.display());
        Ok(package)
    }
}
impl Locked {
    pub fn answers(&self, asked: &Asked) -> bool {
        match (asked, &self.from) {
            (Asked::Listed { version, from: None }, Origin::Skald) => version.takes(self.version),
            (Asked::Listed { version, from: Some(list) }, Origin::Registry(name)) => {
                list == name && version.takes(self.version)
            }
            (Asked::Git { address, at }, Origin::Git(from)) => address == from && self.is_at(at),
            _ => false,
        }
    }
    fn is_at(&self, at: &At) -> bool {
        match at {
            At::Tag(tag) => self.tag.as_ref() == Some(tag),
            At::Rev(rev) => self.commit.as_ref().is_some_and(|c| c.to_string().starts_with(rev.as_str())),
        }
    }
}
impl fmt::Display for Locked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} from {}", self.version, self.from)?;
        self.tag.iter().try_for_each(|tag| write!(f, " with the tag {tag}"))
    }
}
pub fn straight(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir if out.file_name().is_some() => drop(out.pop()),
            Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

#[cfg(test)]
mod tests;
