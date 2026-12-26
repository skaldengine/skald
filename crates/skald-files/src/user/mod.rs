mod folder;
mod shelf;

pub use shelf::{Change, Kept, Shelf};

use folder::Folder;
use std::{
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
    sync::{Arc, PoisonError, RwLock},
    time::Duration,
};

pub trait Drive: Send + Sync {
    fn read(&self, p: &Path) -> Result<Vec<u8>>;
    fn write(&self, p: &Path, b: &[u8]) -> Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;
    fn remove(&self, p: &Path) -> Result<()>;
    fn list(&self, dir: &Path) -> Vec<PathBuf>;
    fn hold(&self, p: &Path, which: Which) -> Result<Box<dyn Held>>;
    fn has_folders(&self) -> bool;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Old,
    New,
    Any,
}
pub trait Held: Send + Sync {
    fn read(&mut self) -> Result<Vec<u8>>;
    fn write(&mut self, b: &[u8]) -> Result<()>;
    fn sync(&mut self) -> Result<()>;
    fn age(&self) -> Option<Duration>;
}

static DRIVE: RwLock<Option<Arc<dyn Drive>>> = RwLock::new(None);

pub fn on(drive: Box<dyn Drive>) {
    *DRIVE.write().unwrap_or_else(PoisonError::into_inner) = Some(drive.into());
}
fn with<T>(ask: impl FnOnce(&dyn Drive) -> T) -> T {
    let drive = DRIVE.read().unwrap_or_else(PoisonError::into_inner).clone();
    ask(drive.as_deref().unwrap_or(&Folder))
}

pub fn read(p: impl AsRef<Path>) -> Result<Vec<u8>> {
    with(|d| d.read(p.as_ref()))
}
pub fn read_to_string(p: impl AsRef<Path>) -> Result<String> {
    String::from_utf8(read(p)?).map_err(|_| Error::new(ErrorKind::InvalidData, "the file is not UTF-8 text"))
}
pub fn write(p: impl AsRef<Path>, b: impl AsRef<[u8]>) -> Result<()> {
    with(|d| d.write(p.as_ref(), b.as_ref()))
}
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    with(|d| d.rename(from.as_ref(), to.as_ref()))
}
pub fn remove(p: impl AsRef<Path>) -> Result<()> {
    with(|d| d.remove(p.as_ref()))
}
pub fn list(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    with(|d| d.list(dir.as_ref()))
}
pub fn hold(p: impl AsRef<Path>, which: Which) -> Result<Box<dyn Held>> {
    with(|d| d.hold(p.as_ref(), which))
}
pub fn has_folders() -> bool {
    with(|d| d.has_folders())
}
