use crate::{
    disk::{self, Held, Open},
    fail::{At, Code, Fail, Result, clean},
    watch::Watch,
};
use skald_files as files;
use skald_packages::{Locked, NAMES, shared, source::Origin, sum::Sum, valid_name};
use std::{
    fs,
    path::{Path, PathBuf},
};

const WORK: &str = ".work";
const SUMS: &str = ".sums";
const LISTS: &str = ".lists";
const PICTURES: &str = ".pictures";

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
            return Err(Fail::new(Code::Content, format!("'{name}' cannot be a package. {NAMES}")));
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
        shared().map(Self::at)
    }
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), open: disk::open }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn find(&self, locked: &Locked) -> Result<Option<PathBuf>> {
        self.have(&Slot::of(locked)?)
    }
    pub(crate) fn have(&self, slot: &Slot) -> Result<Option<PathBuf>> {
        let dir = self.within(&slot.folder)?;
        if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            return Ok(None);
        }
        let (note, wanted) = (self.within(&format!("{SUMS}/{}", slot.folder))?, slot.sum.to_string());
        if fs::read_to_string(&note).is_ok_and(|text| text == wanted) {
            return Ok(Some(dir));
        }
        if sum_of(&dir)? != *slot.sum {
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
    pub(crate) fn picture(&self, url: &str) -> Result<PathBuf> {
        self.within(&format!("{PICTURES}/{}.jpg", disk::short(url)))
    }
    pub(crate) fn settle(&self, staged: &Path, slot: &Slot, watch: Watch) -> Result<PathBuf> {
        if let Some(dir) = self.have(slot)? {
            disk::remove(staged)?;
            return Ok(dir);
        }
        let dir = self.within(&slot.folder)?;
        if let Err(e) = disk::move_folder(staged, &dir, watch) {
            let (there, tidy) = (self.have(slot)?, disk::remove(staged));
            let dir = there.ok_or(e)?;
            return tidy.map(|()| dir);
        }
        let note = self.within(&format!("{SUMS}/{}", slot.folder))?;
        disk::write_whole(&note, slot.sum.to_string().as_bytes())?;
        Ok(dir)
    }
    fn within(&self, name: &str) -> Result<PathBuf> {
        files::within(&self.root, name).at(&self.root)
    }
}

pub(crate) fn sum_of(dir: &Path) -> Result<Sum> {
    Sum::of_folder(dir).map_err(|e| {
        let text = format!("the checksum of {} cannot be computed: {}", dir.display(), clean(format!("{e:#}")));
        Fail::new(Code::Content, text)
    })
}
