//! Pakete schreiben. Gleicher Inhalt in gleicher Reihenfolge ergibt Byte für Byte dieselben Dateien.
use crate::format::{BLOCK, Entry, HEAD, Head, Index, MAGIC, sum};
use crate::manifest::PackId;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::{
    borrow::Cow,
    fs::File,
    io::{BufWriter, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use twox_hash::XxHash3_128;

/// Gepackt wird nur, was mindestens so viel kleiner wird
const PAYS: f64 = 0.95;
/// Erst an so vielen Blöcken probieren, ob es sich lohnt
const PROBE: usize = 8;
/// Darüber wird es kaum noch kleiner, nur langsamer
const LEVEL: i32 = 9;

/// Was in ein Paket soll
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Item {
    /// Pfad im Ordner des Spiels, mit `/`
    pub path: String,
    pub from: PathBuf,
}
/// Fingerabdruck einer ganzen Datei, wie er im Verzeichnis steht
pub fn hash(b: &[u8]) -> String {
    format!("{:032x}", XxHash3_128::oneshot(b))
}

/// Eine angefangene Paketdatei
struct Part {
    path: PathBuf,
    out: BufWriter<File>,
    /// Beginn des Pakets in der Datei
    base: u64,
    pos: u64,
    entries: Vec<Entry>,
    /// So lang wird das Verzeichnis höchstens
    index: u64,
}
impl Part {
    fn new(path: PathBuf, file: File, base: u64) -> Result<Self> {
        let mut out = BufWriter::with_capacity(1 << 20, file);
        // Die Kennung steht sofort auf der Platte: Bricht der Bau ab, erkennt der nächste seine eigene halbe Datei.
        // Wo das Verzeichnis liegt, kommt erst am Ende dazu, vorher ist sie nicht zu lesen
        out.write_all(MAGIC)?;
        out.write_all(&[0; HEAD as usize - MAGIC.len()])?;
        out.flush()?;
        Ok(Self { path, out, base, pos: HEAD, entries: vec![], index: 64 })
    }
    /// Größe der Datei, wenn noch so viel dazukommt
    fn with(&self, data: u64, index: u64) -> u64 {
        let i = self.index + index;
        // Was sich nicht packen lässt, wird durch zstd etwas länger
        self.pos + data + i + i / 128 + 128
    }
    fn finish(mut self) -> Result<PackId> {
        let i = Index { block: BLOCK as u32, entries: self.entries };
        let b = zstd::bulk::compress(&serde_json::to_vec(&i)?, LEVEL)?;
        self.out.write_all(&b)?;
        let h = Head { offset: self.pos, len: b.len() as u64, sum: sum(&b) };
        self.out.seek(SeekFrom::Start(self.base))?;
        self.out.write_all(&h.bytes())?;
        self.out.flush()?;
        let file = self.path.file_name().unwrap_or_default().to_string_lossy().into();
        Ok(PackId { file, id: format!("{:016x}", h.sum) })
    }
}

/// Schreibt `<name>.skp` und, wenn eine Grenze gilt, `<name>.2.skp`, `<name>.3.skp` …
pub struct Writer {
    dir: PathBuf,
    name: String,
    limit: u64,
    part: Option<Part>,
    done: Vec<PackId>,
}
impl Writer {
    /// Keine Datei wird größer als `limit` Bytes. Vorhandene Dateien überschreibt er nie.
    pub fn new(dir: &Path, name: &str, limit: Option<u64>) -> Self {
        Self { dir: dir.into(), name: name.into(), limit: limit.unwrap_or(u64::MAX), part: None, done: vec![] }
    }
    /// An ein Programm anhängen
    pub fn append(exe: &Path) -> Result<Self> {
        let mut f = File::options().write(true).open(exe)?;
        let base = f.seek(SeekFrom::End(0))?;
        let mut w = Self::new(Path::new(""), "", None);
        w.part = Some(Part::new(exe.into(), f, base)?);
        Ok(w)
    }
    fn next(&mut self) -> Result<()> {
        if let Some(p) = self.part.take() {
            self.done.push(p.finish()?);
        }
        let n = self.done.len();
        let p =
            self.dir.join(if n == 0 { format!("{}.skp", self.name) } else { format!("{}.{}.skp", self.name, n + 1) });
        let f = File::create_new(&p).with_context(|| format!("could not create {}", p.display()))?;
        self.part = Some(Part::new(p, f, 0)?);
        Ok(())
    }
    pub fn add(&mut self, path: &str, data: &[u8]) -> Result<()> {
        let blocks = pack(data);
        let new = Entry { path: path.into(), size: data.len() as u64, hash: hash(data), ..Default::default() };
        let head = serde_json::to_vec(&new)?.len() as u64 + 60;
        let (all, room) = (blocks.iter().map(|b| b.0.len() as u64).sum::<u64>(), head + blocks.len() as u64 * 32);
        // Ganz in die nächste Datei, wenn er dort hineinpasst, sonst gestückelt
        let full = self.part.as_ref().is_none_or(|p| p.with(all, room) > self.limit);
        if self.part.is_none() || (full && HEAD + 256 + all + room + room / 128 <= self.limit) {
            self.next()?;
        }
        self.begin(&new, 0);
        for (i, (b, sum)) in blocks.iter().enumerate() {
            if self.part.as_ref().unwrap().with(b.len() as u64, 32) > self.limit {
                if i == 0 {
                    // Nicht einmal der erste Block passt noch dazu
                    self.part.as_mut().unwrap().entries.pop();
                }
                self.next()?;
                self.begin(&new, (i * BLOCK) as u64);
            }
            let p = self.part.as_mut().unwrap();
            p.out.write_all(b)?;
            p.pos += b.len() as u64;
            p.index += 32;
            p.entries.last_mut().unwrap().blocks.push((b.len() as u32, *sum));
        }
        Ok(())
    }
    fn begin(&mut self, e: &Entry, at: u64) {
        let p = self.part.as_mut().unwrap();
        p.index += e.path.len() as u64 * 2 + 140;
        p.entries.push(Entry { at, offset: p.pos, ..e.clone() });
    }
    /// Für Flicken: Diese Datei gibt es nicht mehr.
    pub fn gone(&mut self, path: &str) -> Result<()> {
        if self.part.is_none() {
            self.next()?;
        }
        self.begin(&Entry { path: path.into(), gone: true, ..Default::default() }, 0);
        Ok(())
    }
    /// Rückgabe: die geschriebenen Dateien in ihrer Reihenfolge
    pub fn finish(mut self) -> Result<Vec<PackId>> {
        if let Some(p) = self.part.take() {
            self.done.push(p.finish()?);
        }
        Ok(self.done)
    }
}

/// In Blöcke teilen und packen, wo es lohnt. Jeder mit seiner Prüfsumme
fn pack(data: &[u8]) -> Vec<(Cow<'_, [u8]>, u64)> {
    let raw: Vec<&[u8]> = data.chunks(BLOCK).collect();
    let small = |b: &&[u8]| zstd::bulk::compress(b, LEVEL).ok().filter(|z| z.len() < b.len());
    let len = |z: &Option<Vec<u8>>, b: &&[u8]| z.as_ref().map_or(b.len(), Vec::len) as f64;
    let probe: Vec<_> = raw.iter().step_by(raw.len().div_ceil(PROBE).max(1)).collect();
    let (is, was) = probe
        .par_iter()
        .map(|b| (len(&small(b), b), b.len() as f64))
        .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    let z: Vec<_> = if is > was * PAYS { vec![None; raw.len()] } else { raw.par_iter().map(small).collect() };
    let pays = z.iter().zip(&raw).map(|(z, b)| len(z, b)).sum::<f64>() <= data.len() as f64 * PAYS;
    z.into_par_iter()
        .zip(raw)
        .map(|(z, b)| {
            let b = z.filter(|_| pays).map_or(Cow::Borrowed(b), Cow::Owned);
            let s = sum(&b);
            (b, s)
        })
        .collect()
}
