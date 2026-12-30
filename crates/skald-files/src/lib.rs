mod disk;
mod format;
mod grip;
mod layer;
mod manifest;
mod names;
mod pack;
mod packs;
pub mod personal;
mod release;
mod replace;
mod stream;
pub mod user;
mod workspace;
mod write;

#[cfg(test)]
mod tests;

pub use format::{BLOCK, Entry, is_pack};
pub use grip::Grip;
pub use layer::File;
pub use manifest::{MANIFEST, Manifest, PackId, own_pack, seal};
pub use names::{check_name, lent, place, reach, stays, within};
pub use pack::{Bytes, Pack};
pub use packs::Packs;
pub use release::RELEASE;
pub use replace::{keep_copy, replace, save};
pub use stream::Stream;
pub use workspace::{MARK, Workspace, children, games, is_game};
pub use write::{Item, Writer, hash};

use std::{
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
};

static PACKS: OnceLock<Packs> = OnceLock::new();
static FINISHED: AtomicBool = AtomicBool::new(false);

pub fn mount(p: Packs) -> anyhow::Result<()> {
    PACKS.set(p).map_err(|_| anyhow::anyhow!("The game's pack files are already open"))
}
pub fn add(pack: (Pack, Vec<Entry>)) -> anyhow::Result<()> {
    let packs = PACKS.get().ok_or_else(|| anyhow::anyhow!("The game's pack files are not open yet"))?;
    packs.add(pack)
}
pub fn scene_pack(scene: &str) -> String {
    format!("scene-{}", scene.replace('/', "+"))
}
pub fn has_scene(name: &str) -> bool {
    PACKS.get().is_none_or(|p| p.has_scene(name))
}
pub fn finish() {
    FINISHED.store(true, Ordering::Relaxed);
}
pub fn finished() -> bool {
    FINISHED.load(Ordering::Relaxed)
}
fn inside(p: &Path) -> Option<(&'static Packs, String)> {
    let k = PACKS.get()?;
    Some((k, k.name(p)?))
}
fn missing(p: &Path) -> Error {
    Error::new(ErrorKind::NotFound, format!("{} is missing", p.display()))
}
fn named(p: &Path) -> impl Fn(Error) -> Error {
    move |e| match e.kind() {
        ErrorKind::NotFound => missing(p),
        k => Error::new(k, format!("{} cannot be read: {e}", p.display())),
    }
}

pub fn read(p: impl AsRef<Path>) -> Result<Vec<u8>> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.read(&n),
        None => std::fs::read(p).map_err(named(p)),
    }
}
pub fn read_to_string(p: impl AsRef<Path>) -> Result<String> {
    let p = p.as_ref();
    String::from_utf8(read(p)?)
        .map_err(|_| Error::new(ErrorKind::InvalidData, format!("{} is not UTF-8 text", p.display())))
}
pub fn read_range(p: impl AsRef<Path>, offset: u64, len: usize) -> Result<Vec<u8>> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.read_range(&n, offset, len),
        None => part_of(&std::fs::File::open(p).map_err(named(p))?, p, offset, len),
    }
}
pub fn read_same(p: impl AsRef<Path>, start: &[u8], offset: u64, len: usize) -> Result<Option<Vec<u8>>> {
    let p = p.as_ref();
    if let Some((k, n)) = inside(p) {
        return k.read_range(&n, offset, len).map(Some);
    }
    let f = std::fs::File::open(p).map_err(named(p))?;
    let mut now = vec![0; start.len()];
    match disk::read_at(&f, &mut now, 0) {
        Ok(()) if now == start => part_of(&f, p, offset, len).map(Some),
        Err(e) if e.kind() != ErrorKind::UnexpectedEof => Err(named(p)(e)),
        _ => Ok(None),
    }
}
fn part_of(f: &std::fs::File, p: &Path, offset: u64, len: usize) -> Result<Vec<u8>> {
    ends_before(&p.display(), f.metadata().map_err(named(p))?.len(), offset, len)?;
    let mut b = vec![0; len];
    disk::read_at(f, &mut b, offset).map_err(named(p))?;
    Ok(b)
}
fn ends_before(name: &dyn std::fmt::Display, size: u64, offset: u64, len: usize) -> Result<()> {
    if offset.checked_add(len as u64).is_some_and(|end| end <= size) {
        return Ok(());
    }
    Err(Error::new(ErrorKind::UnexpectedEof, format!("{name} has only {size} bytes")))
}
pub fn open(p: impl AsRef<Path>) -> Result<Stream<'static>> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.stream(&n),
        None => std::fs::File::open(p).map(Stream::Disk).map_err(named(p)),
    }
}
pub fn size(p: impl AsRef<Path>) -> Result<u64> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.get(&n).map(|f| f.size).ok_or_else(|| missing(p)),
        None => std::fs::metadata(p).map(|m| m.len()).map_err(named(p)),
    }
}
pub fn exists(p: impl AsRef<Path>) -> bool {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.get(&n).is_some(),
        None => p.is_file(),
    }
}
pub fn beside(p: impl AsRef<Path>) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let own = if disk::HERE { std::process::id() } else { 0 };
    p.as_ref().with_extension(format!("{own}-{}.tmp", NEXT.fetch_add(1, Ordering::Relaxed)))
}
pub fn list(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let dir = dir.as_ref();
    if let Some((k, n)) = inside(dir) {
        return k.list(&n).map(|f| dir.join(f)).collect();
    }
    on_disk(dir)
}
pub fn walk(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    fn deeper(d: &Path, v: &mut Vec<PathBuf>) {
        for p in std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.is_dir() { deeper(&p, v) } else { v.push(p) }
        }
    }
    let dir = dir.as_ref();
    if let Some((k, n)) = inside(dir) {
        return k.below(&n).map(|f| dir.join(f)).collect();
    }
    let mut v = vec![];
    deeper(dir, &mut v);
    v.sort();
    v
}
fn on_disk(dir: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut v: Vec<_> = all.map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    v
}
