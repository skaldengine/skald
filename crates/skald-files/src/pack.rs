//! Eine geöffnete Paketdatei: Verzeichnis und einzelne Blöcke lesen.
use crate::{
    disk::Disk,
    format::{Entry, HEAD, Head, Index, sum},
};
use anyhow::{Result, anyhow, ensure};
use std::{
    cell::RefCell,
    io::{self, Error, ErrorKind},
    path::{Path, PathBuf},
    sync::Arc,
};
use zstd::bulk::Decompressor;

const COPY: &str = "Copy all files of the game again.";
const LOAD: &str = "Load the game again.";

#[allow(clippy::len_without_is_empty)]
pub trait Bytes: Send + Sync {
    fn len(&self) -> u64;
    fn read_at(&self, at: u64, out: &mut [u8]) -> io::Result<()>;
}

pub struct Pack {
    pub path: PathBuf,
    bytes: Arc<dyn Bytes>,
    pub(crate) help: &'static str,
    /// Prüfsumme des Verzeichnisses. Darin stehen die Prüfsummen aller Blöcke, also gilt sie für alles.
    pub id: u64,
    pub block: u32,
}
impl Pack {
    /// Rückgabe auch: seine Einträge
    pub fn open(p: &Path) -> Result<(Self, Vec<Entry>)> {
        Self::open_at(p, 0)
    }
    pub fn open_at(p: &Path, base: u64) -> Result<(Self, Vec<Entry>)> {
        let name = file_name(p);
        let disk = Disk::open(p, base).map_err(|e| match e.kind() {
            ErrorKind::NotFound => anyhow!("{name} is missing. {COPY}"),
            _ => anyhow!("{name} could not be opened: {e}"),
        })?;
        Self::on(p.into(), Arc::new(disk), COPY)
    }
    pub fn from_bytes(name: &str, bytes: Arc<dyn Bytes>) -> Result<(Self, Vec<Entry>)> {
        Self::on(name.into(), bytes, LOAD)
    }
    fn on(path: PathBuf, bytes: Arc<dyn Bytes>, help: &'static str) -> Result<(Self, Vec<Entry>)> {
        let (h, i) = index(&*bytes).map_err(|e| anyhow!("{} is damaged ({e}). {help}", file_name(&path)))?;
        Ok((Self { path, bytes, help, id: h.sum, block: i.block }, i.entries))
    }
    pub(crate) fn id(&self) -> String {
        format!("{:016x}", self.id)
    }
    /// Inhalt eines Blocks prüfen, der schon an seinem Platz steht
    pub(crate) fn check(&self, b: &[u8], check: u64) -> io::Result<()> {
        if sum(b) == check { Ok(()) } else { Err(self.damaged()) }
    }
    /// Einen gelesenen Block prüfen und nach `out` auspacken. `out` ist genau so lang wie sein Inhalt.
    pub(crate) fn unpack(&self, b: &[u8], check: u64, out: &mut [u8]) -> io::Result<()> {
        self.check(b, check)?;
        if b.len() == out.len() {
            out.copy_from_slice(b);
        } else if !unpack(b, out) {
            return Err(self.damaged());
        }
        Ok(())
    }
    /// So viele Bytes ab dieser Stelle, wie sie in der Datei stehen
    pub(crate) fn fetch(&self, at: u64, out: &mut [u8]) -> io::Result<()> {
        self.bytes.read_at(at, out).map_err(|e| match e.kind() {
            ErrorKind::UnexpectedEof => self.damaged(),
            k => Error::new(k, format!("{} cannot be read: {e}", file_name(&self.path))),
        })
    }
    pub(crate) fn damaged(&self) -> Error {
        let n = file_name(&self.path);
        Error::new(ErrorKind::InvalidData, format!("{n} is damaged. {}", self.help))
    }
}
/// Rückgabe: Es kam genau so viel heraus, wie hineinpasst.
fn unpack(b: &[u8], out: &mut [u8]) -> bool {
    // Der Entpacker braucht Speicher, darum behält ihn jeder Thread
    thread_local!(static UNPACK: RefCell<Option<Decompressor<'static>>> = const { RefCell::new(None) });
    UNPACK.with_borrow_mut(|z| {
        if z.is_none() {
            *z = Decompressor::new().ok();
        }
        z.as_mut().and_then(|z| z.decompress_to_buffer(b, out).ok()) == Some(out.len())
    })
}
fn index(f: &dyn Bytes) -> Result<(Head, Index)> {
    let mut b = [0; HEAD as usize];
    f.read_at(0, &mut b)?;
    let h = Head::parse(&b)?;
    let end = h.offset.checked_add(h.len);
    ensure!(h.offset >= HEAD && end.is_some_and(|e| e <= f.len()), "the file is too short");
    let mut b = vec![0; usize::try_from(h.len)?];
    f.read_at(h.offset, &mut b)?;
    ensure!(sum(&b) == h.sum, "wrong checksum");
    let i: Index = serde_json::from_slice(&zstd::decode_all(&b[..])?)?;
    ensure!(i.block > 0, "wrong block size");
    Ok((h, i))
}
pub(crate) fn file_name(p: &Path) -> std::borrow::Cow<'_, str> {
    p.file_name().unwrap_or(p.as_os_str()).to_string_lossy()
}
