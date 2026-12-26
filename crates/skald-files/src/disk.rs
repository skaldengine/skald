use crate::pack::Bytes;
use std::{
    fs::File,
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

pub(crate) const HERE: bool = cfg!(any(windows, unix));
const HANDLES: usize = 16;
static THREADS: AtomicUsize = AtomicUsize::new(0);
thread_local!(static MINE: usize = THREADS.fetch_add(1, Ordering::Relaxed) % HANDLES);

pub(crate) struct Disk {
    path: PathBuf,
    base: u64,
    len: u64,
    handles: [OnceLock<File>; HANDLES],
}
impl Disk {
    pub fn open(path: &Path, base: u64) -> Result<Self> {
        let file = File::open(path).map_err(|e| if e.kind() == ErrorKind::Unsupported { none() } else { e })?;
        let len = file.metadata()?.len().saturating_sub(base);
        let me = Self { path: path.into(), base, len, handles: Default::default() };
        me.handles[0].set(file).ok();
        Ok(me)
    }
    fn handle(&self) -> Result<&File> {
        let mine = &self.handles[MINE.with(|m| *m)];
        if let Some(file) = mine.get() {
            return Ok(file);
        }
        let file = File::open(&self.path)?;
        Ok(mine.get_or_init(|| file))
    }
}
impl Bytes for Disk {
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<()> {
        read_at(self.handle()?, out, self.base.saturating_add(at))
    }
}

pub(crate) fn read_at(file: &File, mut out: &mut [u8], mut at: u64) -> Result<()> {
    while !out.is_empty() {
        match some_at(file, out, at) {
            Ok(0) => return Err(Error::new(ErrorKind::UnexpectedEof, "the file is too short")),
            Ok(n) => (out, at) = (&mut out[n..], at + n as u64),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
#[cfg(windows)]
fn some_at(file: &File, out: &mut [u8], at: u64) -> Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, out, at)
}
#[cfg(unix)]
fn some_at(file: &File, out: &mut [u8], at: u64) -> Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, out, at)
}
#[cfg(not(any(windows, unix)))]
fn some_at(_: &File, _: &mut [u8], _: u64) -> Result<usize> {
    Err(none())
}
fn none() -> Error {
    Error::new(ErrorKind::Unsupported, "There is no disk here")
}
