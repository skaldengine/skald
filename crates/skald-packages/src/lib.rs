pub mod choose;
mod clash;
pub mod contents;
pub mod docs;
pub mod folders;
pub mod index;
pub mod lacks;
mod layers;
pub mod lock;
pub mod manifest;
pub mod moved;
mod places;
mod replaces;
pub mod source;
mod stage;
pub mod sum;
mod tree;
mod version;

pub use index::Index;
pub use lock::{Lock, Locked};
pub use manifest::Manifest;
pub use places::{Places, shared, straight};
pub use version::{Version, Wish};

use anyhow::{Context, Result, ensure};
use skald_files as files;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use sum::Sum;

pub const ENGINE: Version = Version([0, 1, 0]);
const NAMED: [&str; 3] = ["scripts", "prefabs", "scenes"];

#[derive(Clone, Debug)]
pub struct Package {
    pub info: Manifest,
    pub dir: PathBuf,
    pub locked: Option<Locked>,
}
#[derive(Clone, Debug, Default)]
pub struct Packages {
    pub game: PathBuf,
    pub list: Arc<Vec<Package>>,
    pub stage: Option<PathBuf>,
}

pub const NAMES: &str = "A name has only a-z, 0-9 and _, and is not 'skald', 'engine', 'game' or a word that \
                         Windows keeps, such as 'con'";
pub fn valid_name(n: &str) -> bool {
    let known = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
    !n.is_empty() && !["skald", "engine", "game"].contains(&n) && !contents::is_device(n) && n.bytes().all(known)
}
impl Package {
    pub fn read(dir: &Path) -> Result<Self> {
        let package = Self::at(dir)?;
        let (f, folder) = (dir.join("package.toml"), dir.file_name().unwrap_or_default().to_string_lossy());
        let name = &package.info.name;
        ensure!(*name == folder, "{}: the name is '{name}', but the folder is '{folder}'", f.display());
        Ok(package)
    }
    fn at(dir: &Path) -> Result<Self> {
        let f = dir.join("package.toml");
        let info = Manifest::parse(&files::read_to_string(&f)?).with_context(|| format!("error in {}", f.display()))?;
        Ok(Self { info, dir: dir.into(), locked: None })
    }
    pub fn list(&self, dir: impl AsRef<Path>) -> Vec<PathBuf> {
        self.seen(files::list(self.dir.join(dir)))
    }
    pub fn walk(&self, dir: impl AsRef<Path>) -> Vec<PathBuf> {
        self.seen(files::walk(self.dir.join(dir)))
    }
    pub fn file(&self, rel: &str) -> Option<PathBuf> {
        files::within(&self.dir, rel).ok().filter(|p| !is_hidden(Path::new(rel)) && files::exists(p))
    }
    pub fn change(&self) -> Option<String> {
        let sum = self.locked.as_ref()?.sum.as_ref()?;
        let what: String = match Sum::of_folder(&self.dir) {
            Ok(have) if have == *sum => return None,
            Ok(_) => "is not as it was loaded".into(),
            Err(e) => format!("cannot be read: {e:#}"),
        };
        let (name, dir) = (&self.info.name, self.dir.display());
        Some(format!(
            "{dir} {what}. Delete this folder and run 'skald package fetch'. To change a package, run 'skald package \
             own {name}' first"
        ))
    }
    fn seen(&self, mut all: Vec<PathBuf>) -> Vec<PathBuf> {
        all.retain(|p| p.strip_prefix(&self.dir).is_ok_and(|p| !is_hidden(p)));
        all
    }
}
pub fn is_hidden(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.') && c.as_os_str() != ".")
}
pub fn all_in(home: &Path) -> Vec<Result<Package>> {
    let Ok(dirs) = std::fs::read_dir(home) else { return vec![] };
    let mut dirs: Vec<PathBuf> = dirs.flatten().map(|d| d.path()).collect();
    dirs.sort();
    dirs.iter().filter(|d| d.join("package.toml").exists()).map(|d| Package::read(d)).collect()
}

impl Packages {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn changes(&self) -> Vec<String> {
        self.list.iter().filter_map(Package::change).collect()
    }
    pub fn switches_on(&self, part: &str) -> bool {
        self.list.iter().any(|p| p.info.native.iter().any(|n| n == part))
    }
    pub fn dirs(&self) -> impl Iterator<Item = &Path> {
        self.list.iter().map(|p| p.dir.as_path())
    }
    pub fn path(&self, rel: &str) -> std::io::Result<PathBuf> {
        let own = files::within(&self.game, rel)?;
        if self.is_empty() || files::exists(&own) {
            return Ok(own);
        }
        if let Some(lent) = self.lent(rel) {
            return Ok(lent);
        }
        Ok(self.packed(rel)?.unwrap_or(own))
    }
    fn packed(&self, rel: &str) -> std::io::Result<Option<PathBuf>> {
        let Some((top, rest)) = rel.split_once('/').filter(|_| !is_hidden(Path::new(rel))) else { return Ok(None) };
        if NAMED.contains(&top) {
            let Some((name, rest)) = rest.split_once('/') else { return Ok(None) };
            let Some(p) = self.list.iter().find(|p| p.info.name == name) else { return Ok(None) };
            let p = files::within(&p.dir, &format!("{top}/{rest}"))?;
            return Ok((files::exists(&p) || p.is_dir()).then_some(p));
        }
        let found = self.dirs().find(|d| files::exists(d.join(rel)));
        found.map(|d| files::within(d, rel)).transpose()
    }
    pub fn brings(&self, rel: &str) -> Option<PathBuf> {
        let own = files::within(&self.game, rel).ok()?;
        if files::exists(&own) || own.is_dir() { None } else { self.packed(rel).ok()? }
    }
    pub fn is_example(&self, scene: &str) -> bool {
        scene.contains('/') && self.brings(&format!("scenes/{scene}.toml")).is_some()
    }
    pub fn examples(&self) -> Vec<String> {
        let toml = |p: &PathBuf| p.extension().is_some_and(|x| x == "toml");
        let of = |p: &Package| {
            let all = p.list("scenes").into_iter().filter(toml);
            all.filter_map(|f| Some(format!("{}/{}", p.info.name, f.file_stem()?.to_str()?))).collect::<Vec<_>>()
        };
        let mut all: Vec<String> = self.list.iter().flat_map(of).filter(|s| self.is_example(s)).collect();
        all.sort();
        all
    }
    pub fn raw(&self, rel: &str) -> Option<PathBuf> {
        files::check_name(rel).ok()?;
        let packs = self.dirs().filter(|_| !is_hidden(Path::new(rel)));
        let mut all = std::iter::once(self.game.as_path()).chain(packs).map(|d| (d, d.join(rel)));
        all.find(|(d, p)| files::exists(p) && files::stays(d, p)).map(|f| f.1)
    }
    pub fn allows(&self, rel: &str) -> std::io::Result<()> {
        self.places().try_for_each(|d| files::within(d, rel).map(drop))
    }
    pub fn places(&self) -> impl Iterator<Item = &Path> {
        std::iter::once(self.game.as_path()).chain(self.dirs())
    }
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let names = |all: Vec<PathBuf>| {
            let all = all.into_iter().filter(|p| p.extension().is_some_and(|x| x == ext));
            all.filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).collect::<Vec<_>>()
        };
        let mut v = names(files::list(self.game.join(dir)));
        if self.is_empty() || ["scenes", "bots"].contains(&dir) {
            return v;
        }
        v.extend(names(self.lent_in(dir)));
        let named = NAMED.contains(&dir);
        for p in self.list.iter() {
            let full = |n: String| if named { format!("{}/{n}", p.info.name) } else { n };
            v.extend(names(p.list(dir)).into_iter().map(full));
        }
        v.sort();
        v.dedup();
        v
    }
}

#[cfg(test)]
mod scratch;
#[cfg(test)]
mod tests;
