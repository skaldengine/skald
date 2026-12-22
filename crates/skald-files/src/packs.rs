//! Alle Pakete eines Spiels zusammen: Spätere gehen vor, und wer liest, merkt nichts von der Aufteilung.
use crate::{
    Entry, Stream,
    manifest::{Manifest, own_pack},
    missing,
    pack::{Pack, file_name},
};
use anyhow::{Result, ensure};
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    io::{self, Error, ErrorKind},
    path::{Component, Path, PathBuf},
};

/// So viele Blöcke auf einmal von der Platte. Große Stücke liest sie viel schneller als viele kleine
const RUN: usize = 64;

struct At {
    pack: u32,
    offset: u64,
    len: u32,
    sum: u64,
}
/// Eine Datei in den Paketen
pub struct File {
    pub size: u64,
    pub hash: String,
    block: u32,
    blocks: Vec<At>,
}
impl File {
    pub(crate) fn block_size(&self) -> u64 {
        self.block as u64
    }
    /// Inhalt eines Blocks in Bytes
    fn len(&self, i: usize) -> usize {
        (self.size - i as u64 * self.block_size()).min(self.block_size()) as usize
    }
    /// Platz in den Paketen
    pub fn stored(&self) -> u64 {
        self.blocks.iter().map(|b| b.len as u64).sum()
    }
}

pub struct Packs {
    root: PathBuf,
    pub packs: Vec<Pack>,
    files: BTreeMap<String, File>,
    /// Kleingeschrieben → richtiger Name: unter Windows darf ein Spiel seine Dateien auch anders schreiben
    lower: HashMap<String, String>,
}
impl Packs {
    /// Die Pakete des fertigen Spiels in diesem Ordner: erst die der Liste, dann `patch*.skp` nach Nummer.
    /// `None`, wenn es aus losen Dateien besteht.
    pub fn of(root: &Path, m: &Manifest) -> Result<Option<Self>> {
        if m.packs.is_empty() {
            return Ok(None);
        }
        let mut packs = vec![];
        for p in &m.packs {
            let k = Pack::open(&root.join(&p.file))?;
            ensure!(
                format!("{:016x}", k.0.id) == p.id,
                "{} belongs to another version of the game. Copy all files of the game again.",
                p.file
            );
            packs.push(k);
        }
        for p in patches(root) {
            packs.push(Pack::open(&p)?);
        }
        Self::join(root, packs).map(Some)
    }
    /// Das Paket, das im Programm selbst steckt
    pub fn single(exe: &Path) -> Result<Option<(Self, Manifest)>> {
        let Some((base, m)) = own_pack(exe)? else { return Ok(None) };
        let k = Pack::open_at(exe, base)?;
        Ok(Some((Self::join(exe.parent().unwrap_or(Path::new(".")), vec![k])?, m)))
    }
    /// Spätere Pakete ersetzen Einträge der früheren. `root` ist der Ordner, für den sie stehen.
    pub fn join(root: &Path, list: Vec<(Pack, Vec<Entry>)>) -> Result<Self> {
        let (mut packs, mut files) = (vec![], BTreeMap::<String, File>::new());
        for (k, entries) in list {
            for e in entries {
                add(&mut files, &k, packs.len() as u32, e)
                    .ok_or_else(|| anyhow::anyhow!("{} does not fit the pack files before it", file_name(&k.path)))?;
            }
            packs.push(k);
        }
        for (n, f) in &files {
            ensure!(
                f.blocks.len() as u64 == f.size.div_ceil(f.block_size()),
                "The rest of {n} is missing. Copy all files of the game again."
            );
        }
        let lower = files.keys().map(|k| (k.to_lowercase(), k.clone())).collect();
        Ok(Self { root: root.into(), packs, files, lower })
    }

    /// Name in den Paketen, `None` für Pfade außerhalb des Spielordners
    pub(crate) fn name(&self, p: &Path) -> Option<String> {
        let mut v: Vec<std::borrow::Cow<str>> = vec![];
        for c in p.strip_prefix(&self.root).ok()?.components() {
            match c {
                Component::Normal(n) => v.push(n.to_string_lossy()),
                Component::ParentDir => drop(v.pop()?),
                _ => {}
            }
        }
        Some(v.join("/"))
    }
    pub fn get(&self, n: &str) -> Option<&File> {
        self.files.get(n).or_else(|| self.files.get(self.lower.get(&n.to_lowercase())?))
    }
    fn find(&self, n: &str) -> io::Result<&File> {
        self.get(n).ok_or_else(|| missing(Path::new(n)))
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &File)> {
        self.files.iter()
    }
    /// Namen der Dateien direkt in diesem Ordner
    pub fn list(&self, dir: &str) -> impl Iterator<Item = &str> {
        self.below(dir).filter(|k| !k.contains('/'))
    }
    /// Auch die in Unterordnern
    pub fn below(&self, dir: &str) -> impl Iterator<Item = &str> {
        let pre = if dir.is_empty() { String::new() } else { format!("{dir}/") };
        let from = self.files.range(pre.clone()..);
        from.map_while(move |(k, _)| k.strip_prefix(&pre))
    }

    pub fn read(&self, n: &str) -> io::Result<Vec<u8>> {
        let f = self.find(n)?;
        let mut b = vec![0; f.size as usize];
        self.range(f, 0, &mut b)?;
        Ok(b)
    }
    pub fn read_range(&self, n: &str, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        let f = self.find(n)?;
        if offset.checked_add(len as u64).is_none_or(|e| e > f.size) {
            return Err(Error::new(ErrorKind::UnexpectedEof, format!("{n} has only {} bytes", f.size)));
        }
        let mut b = vec![0; len];
        self.range(f, offset, &mut b)?;
        Ok(b)
    }
    pub fn stream(&self, n: &str) -> io::Result<Stream<'_>> {
        Ok(Stream::packed(self, self.find(n)?))
    }
    /// Der Bereich muss in der Datei liegen
    pub(crate) fn range(&self, f: &File, offset: u64, out: &mut [u8]) -> io::Result<()> {
        let len = out.len();
        let b = f.block as usize;
        let (mut i, skip) = ((offset / b as u64) as usize, (offset % b as u64) as usize);
        let lead = if skip > 0 { (b - skip).min(len) } else { 0 };
        let (head, rest) = out.split_at_mut(lead);
        if lead > 0 {
            self.piece(f, i, skip, head)?;
            i += 1;
        }
        // Alles bis zum letzten ganzen Block am Stück, auch der kurze am Ende der Datei ist ein ganzer
        let whole = if offset + len as u64 == f.size { rest.len() } else { rest.len() / b * b };
        let (whole, tail) = rest.split_at_mut(whole);
        if !tail.is_empty() {
            self.piece(f, i + whole.len() / b, 0, tail)?;
        }
        whole.par_chunks_mut(RUN * b).enumerate().try_for_each(|(k, o)| self.run(f, i + k * RUN, o))
    }
    /// Ganze Blöcke: einmal lesen, was in der Datei hintereinander steht, dann auf mehreren Threads auspacken
    fn run(&self, f: &File, first: usize, out: &mut [u8]) -> io::Result<()> {
        let b = f.block as usize;
        let v = &f.blocks[first..first + out.len().div_ceil(b)];
        if v.windows(2).any(|w| w[0].pack != w[1].pack) {
            // Hier geht es in der nächsten Paketdatei weiter
            return out.chunks_mut(b).enumerate().try_for_each(|(k, o)| self.piece(f, first + k, 0, o));
        }
        let (p, start) = (&self.packs[v[0].pack as usize], v[0].offset);
        let stored: usize = v.iter().map(|a| a.len as usize).sum();
        if stored == out.len() {
            p.fetch(start, out)?;
            return v.par_iter().zip(out.par_chunks(b)).with_min_len(8).try_for_each(|(a, o)| p.check(o, a.sum));
        }
        let mut z = vec![0; stored];
        p.fetch(start, &mut z)?;
        v.par_iter().zip(out.par_chunks_mut(b)).try_for_each(|(a, o)| {
            let at = (a.offset - start) as usize;
            p.unpack(&z[at..at + a.len as usize], a.sum, o)
        })
    }
    /// Teil eines Blocks, ab `skip`
    fn piece(&self, f: &File, i: usize, skip: usize, out: &mut [u8]) -> io::Result<()> {
        let (a, mut b) = (&f.blocks[i], vec![0; f.len(i)]);
        let p = &self.packs[a.pack as usize];
        if a.len as usize == b.len() {
            p.fetch(a.offset, &mut b)?;
            p.check(&b, a.sum)?;
        } else {
            let mut z = vec![0; a.len as usize];
            p.fetch(a.offset, &mut z)?;
            p.unpack(&z, a.sum, &mut b)?;
        }
        out.copy_from_slice(&b[skip..skip + out.len()]);
        Ok(())
    }
}
/// `None`: Der Eintrag setzt ein Stück fort, das es nicht gibt.
fn add(files: &mut BTreeMap<String, File>, k: &Pack, pack: u32, e: Entry) -> Option<()> {
    if e.gone {
        files.remove(&e.path);
        return Some(());
    }
    let mut offset = e.offset;
    let new = e.blocks.iter().map(|&(len, sum)| {
        let a = At { pack, offset, len, sum };
        offset += len as u64;
        a
    });
    if e.at > 0 {
        let f = files.get_mut(&e.path)?;
        let fits = f.hash == e.hash && f.block == k.block && f.blocks.len() as u64 * k.block as u64 == e.at;
        return fits.then(|| f.blocks.extend(new));
    }
    let blocks = new.collect();
    files.insert(e.path, File { size: e.size, hash: e.hash, block: k.block, blocks });
    Some(())
}
/// `patch*.skp` im Ordner, kleine Nummern zuerst: `patch2` vor `patch10`, `patch1` vor `patch1.2`
pub(crate) fn patches(root: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = crate::on_disk(root)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "skp") && file_name(p).starts_with("patch"))
        .collect();
    v.sort_by_cached_key(|p| order(&p.file_stem().unwrap_or_default().to_string_lossy()));
    v
}
/// Zahlen im Namen zählen als Zahlen
fn order(s: &str) -> Vec<(String, u64)> {
    let mut v = vec![(String::new(), 0u64)];
    for c in s.chars() {
        let last = v.last_mut().unwrap();
        match c.to_digit(10) {
            Some(d) => last.1 = last.1.saturating_mul(10).saturating_add(d as u64),
            None if last.1 > 0 => v.push((c.into(), 0)),
            None => last.0.push(c),
        }
    }
    v
}
