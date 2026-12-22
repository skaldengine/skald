//! Eine geöffnete Paketdatei: Verzeichnis und einzelne Blöcke lesen.
use crate::format::{Entry, HEAD, Head, Index, sum};
use anyhow::{Result, anyhow, ensure};
use std::{
    cell::RefCell,
    fs::File,
    io::{self, Error, ErrorKind},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};
use zstd::bulk::Decompressor;

/// Windows lässt je geöffneter Datei nur einen Leser zugleich zu, darum ist jede mehrfach offen. Ein Thread bleibt
/// bei seiner: nur wer an derselben der Reihe nach liest, für den liest Windows voraus.
const HANDLES: usize = 16;
static THREADS: AtomicUsize = AtomicUsize::new(0);
thread_local!(static MINE: usize = THREADS.fetch_add(1, Ordering::Relaxed) % HANDLES);

pub struct Pack {
    pub path: PathBuf,
    /// Beginn in der Datei, größer 0 bei einem Paket, das im Programm steckt
    base: u64,
    handles: [OnceLock<File>; HANDLES],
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
        let f = File::open(p).map_err(|e| match e.kind() {
            ErrorKind::NotFound => anyhow!("{name} is missing. Copy all files of the game again."),
            _ => anyhow!("{name} could not be opened: {e}"),
        })?;
        let (h, i) =
            index(&f, base).map_err(|e| anyhow!("{name} is damaged ({e}). Copy all files of the game again."))?;
        let me = Self { path: p.into(), base, handles: Default::default(), id: h.sum, block: i.block };
        me.handles[0].set(f).ok();
        Ok((me, i.entries))
    }
    fn handle(&self) -> io::Result<&File> {
        let h = &self.handles[MINE.with(|m| *m)];
        if let Some(f) = h.get() {
            return Ok(f);
        }
        // Zwei Threads können hier zugleich öffnen, dann bleibt eine der beiden übrig
        let f = File::open(&self.path)?;
        Ok(h.get_or_init(|| f))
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
        read_at(self.handle()?, out, self.base + at).map_err(|e| match e.kind() {
            ErrorKind::UnexpectedEof => self.damaged(),
            k => Error::new(k, format!("{} cannot be read: {e}", file_name(&self.path))),
        })
    }
    pub(crate) fn damaged(&self) -> Error {
        let n = file_name(&self.path);
        Error::new(ErrorKind::InvalidData, format!("{n} is damaged. Copy all files of the game again."))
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
fn index(f: &File, base: u64) -> Result<(Head, Index)> {
    let mut b = [0; HEAD as usize];
    read_at(f, &mut b, base)?;
    let h = Head::parse(&b)?;
    let end = h.offset.checked_add(h.len).and_then(|e| e.checked_add(base));
    ensure!(h.offset >= HEAD && end.is_some_and(|e| f.metadata().is_ok_and(|m| e <= m.len())), "the file is too short");
    let mut b = vec![0; h.len as usize];
    read_at(f, &mut b, base + h.offset)?;
    ensure!(sum(&b) == h.sum, "wrong checksum");
    let i: Index = serde_json::from_slice(&zstd::decode_all(&b[..])?)?;
    ensure!(i.block > 0, "wrong block size");
    Ok((h, i))
}
pub(crate) fn file_name(p: &Path) -> std::borrow::Cow<'_, str> {
    p.file_name().unwrap_or(p.as_os_str()).to_string_lossy()
}

/// Ab einer Stelle lesen, ohne eine gemeinsame Leseposition
pub(crate) fn read_at(f: &File, mut b: &mut [u8], mut at: u64) -> io::Result<()> {
    while !b.is_empty() {
        #[cfg(windows)]
        let r = std::os::windows::fs::FileExt::seek_read(f, b, at);
        #[cfg(unix)]
        let r = std::os::unix::fs::FileExt::read_at(f, b, at);
        match r {
            Ok(0) => return Err(Error::new(ErrorKind::UnexpectedEof, "the file is too short")),
            Ok(n) => (b, at) = (&mut b[n..], at + n as u64),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
