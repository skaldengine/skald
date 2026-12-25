use crate::{
    disk::{self, Held, Open},
    fail::{At, Code, Fail, Result, clean},
    loader::SumOf,
    watch::Watch,
};
use skald_files as files;
use skald_packages::{Locked, source::Origin, sum::Sum, valid_name};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const WORK: &str = ".work";
const SUMS: &str = ".sums";
const LISTS: &str = ".lists";

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
    pub(crate) open: Open,
}

pub(crate) struct Slot<'a> {
    pub folder: String,
    pub sum: &'a Sum,
}

impl<'a> Slot<'a> {
    pub(crate) fn of(locked: &'a Locked) -> Result<Self> {
        let name = clean(&locked.name);
        if !valid_name(&locked.name) {
            let text = format!("'{name}' cannot be a package, a name has only a-z, 0-9 and _, and is not 'skald'");
            return Err(Fail::new(Code::Content, text));
        }
        let both = locked.folder().zip(locked.sum.as_ref()).filter(|_| locked.from != Origin::Folder);
        let (folder, sum) = both.ok_or_else(|| {
            let text = format!("the package '{name}' is a folder on this computer, there is nothing to load");
            Fail::new(Code::Content, text)
        })?;
        Ok(Self { folder, sum })
    }
}

impl Store {
    pub fn usual() -> Option<Self> {
        let set = |name: &str| env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
        let root = if cfg!(windows) {
            set("LOCALAPPDATA")?.join("Skald")
        } else if cfg!(target_os = "macos") {
            env::home_dir()?.join("Library/Caches/Skald")
        } else {
            set("XDG_CACHE_HOME").or_else(|| Some(env::home_dir()?.join(".cache")))?.join("skald")
        };
        Some(Self::at(root.join("packages")))
    }
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), open: disk::open }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn find(&self, locked: &Locked, sum: SumOf) -> Result<Option<PathBuf>> {
        self.have(&Slot::of(locked)?, sum)
    }
    pub(crate) fn have(&self, slot: &Slot, sum: SumOf) -> Result<Option<PathBuf>> {
        let dir = self.within(&slot.folder)?;
        if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            return Ok(None);
        }
        let (note, wanted) = (self.within(&format!("{SUMS}/{}", slot.folder))?, slot.sum.to_string());
        if fs::read_to_string(&note).is_ok_and(|text| text == wanted) {
            return Ok(Some(dir));
        }
        if sum_of(sum, &dir)? != *slot.sum {
            let dir = dir.display();
            let text = format!("{dir} does not hold what belongs there. Delete this folder and try again");
            return Err(Fail::new(Code::Content, text));
        }
        disk::write_whole(&note, wanted.as_bytes())?;
        Ok(Some(dir))
    }
    pub(crate) fn hold(&self, name: &str, watch: Watch) -> Result<Held> {
        disk::hold(&self.work(&format!("{name}.lock"))?, watch)
    }
    pub(crate) fn work(&self, name: &str) -> Result<PathBuf> {
        self.within(&format!("{WORK}/{name}"))
    }
    pub(crate) fn list(&self, name: &str) -> Result<PathBuf> {
        self.within(&format!("{LISTS}/{name}.json"))
    }
    pub(crate) fn settle(&self, staged: &Path, slot: &Slot, sum: SumOf) -> Result<PathBuf> {
        if let Some(dir) = self.have(slot, sum)? {
            disk::remove(staged)?;
            return Ok(dir);
        }
        let dir = self.within(&slot.folder)?;
        if let Err(e) = disk::patient(|| fs::rename(staged, &dir)) {
            let there = self.have(slot, sum)?;
            disk::remove(staged)?;
            return there.ok_or_else(|| Fail::file(&e, &dir));
        }
        let note = self.within(&format!("{SUMS}/{}", slot.folder))?;
        disk::write_whole(&note, slot.sum.to_string().as_bytes())?;
        Ok(dir)
    }
    fn within(&self, name: &str) -> Result<PathBuf> {
        files::within(&self.root, name).at(&self.root)
    }
}

pub(crate) fn sum_of(sum: SumOf, dir: &Path) -> Result<Sum> {
    sum(dir).map_err(|e| {
        let text = format!("the checksum of {} cannot be computed: {}", dir.display(), clean(format!("{e:#}")));
        Fail::new(Code::Content, text)
    })
}
