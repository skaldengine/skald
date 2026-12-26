use super::{Drive, Held, Which};
use crate::{disk::HERE, on_disk, replace};
use std::{
    fs::{File, OpenOptions, create_dir_all},
    io::{Read, Result, Seek, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) struct Folder;

fn above(p: &Path) -> Result<()> {
    p.parent().map_or(Ok(()), create_dir_all)
}
impl Drive for Folder {
    fn read(&self, p: &Path) -> Result<Vec<u8>> {
        std::fs::read(p)
    }
    fn write(&self, p: &Path, b: &[u8]) -> Result<()> {
        above(p)?;
        let mut f = File::create(p)?;
        f.write_all(b)?;
        f.sync_all()
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        replace(from, to)
    }
    fn remove(&self, p: &Path) -> Result<()> {
        std::fs::remove_file(p)
    }
    fn list(&self, dir: &Path) -> Vec<PathBuf> {
        on_disk(dir)
    }
    fn hold(&self, p: &Path, which: Which) -> Result<Box<dyn Held>> {
        let mut open = OpenOptions::new();
        open.read(true).write(true);
        match which {
            Which::Old => {}
            Which::New => {
                open.create_new(true);
            }
            Which::Any => {
                open.create(true).truncate(false);
            }
        }
        if which != Which::Old {
            above(p)?;
        }
        let f = open.open(p)?;
        f.try_lock()?;
        Ok(Box::new(Locked(f)))
    }
    fn has_folders(&self) -> bool {
        HERE
    }
}

struct Locked(File);
impl Held for Locked {
    fn read(&mut self) -> Result<Vec<u8>> {
        let mut b = vec![];
        self.0.rewind()?;
        self.0.read_to_end(&mut b)?;
        Ok(b)
    }
    fn write(&mut self, b: &[u8]) -> Result<()> {
        self.0.set_len(0)?;
        self.0.rewind()?;
        self.0.write_all(b)
    }
    fn sync(&mut self) -> Result<()> {
        self.0.sync_all()
    }
    fn age(&self) -> Option<Duration> {
        self.0.metadata().and_then(|m| m.modified()).ok()?.elapsed().ok()
    }
}
