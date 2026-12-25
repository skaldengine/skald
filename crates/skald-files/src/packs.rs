//! Alle Pakete eines Spiels zusammen: Spätere gehen vor, und wer liest, merkt nichts von der Aufteilung.
use crate::{
    Entry, Stream,
    layer::{File, Layer},
    manifest::{Manifest, PackId, own_pack},
    missing,
    pack::{Pack, file_name},
};
use anyhow::{Result, ensure};
use rayon::prelude::*;
use std::{
    collections::BTreeSet,
    io::{self, Error, ErrorKind},
    path::{Component, Path, PathBuf},
    sync::{Mutex, PoisonError},
};

/// So viele Blöcke auf einmal von der Platte. Große Stücke liest sie viel schneller als viele kleine
const RUN: usize = 64;

type Loaded = (Pack, Vec<Entry>);

struct Wanted {
    file: String,
    group: String,
    id: String,
}
impl Wanted {
    fn new(p: &PackId) -> Self {
        Self { file: p.file.clone(), group: group(&p.file).into(), id: p.id.clone() }
    }
}
pub struct Packs {
    root: PathBuf,
    first: Layer,
    wanted: Vec<Wanted>,
    waiting: Mutex<Vec<Loaded>>,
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
                k.0.id() == p.id,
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
    pub fn join(root: &Path, list: Vec<Loaded>) -> Result<Self> {
        Ok(Self { root: root.into(), first: Layer::new(list)?, wanted: vec![], waiting: Default::default() })
    }
    pub fn awaiting(root: &Path, m: &Manifest) -> Self {
        let wanted = m.packs.iter().map(Wanted::new).collect();
        Self { root: root.into(), first: Layer::default(), wanted, waiting: Default::default() }
    }
    pub fn add(&self, (pack, entries): Loaded) -> Result<()> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let name = file_name(&pack.path).into_owned();
        let other = self.wanted.iter().any(|w| w.file == name) && !self.wanted.iter().any(|w| w.id == pack.id());
        ensure!(!other, "{name} belongs to another version of the game. {}", pack.help);
        if self.has(&pack.id()) || waiting.iter().any(|w| w.0.id == pack.id) {
            return Ok(());
        }
        let group = self.wanted.iter().find(|w| w.id == pack.id()).map(|w| &w.group);
        let parts: Vec<_> = self.wanted.iter().filter(|w| Some(&w.group) == group).map(|w| &w.id).collect();
        waiting.push((pack, entries));
        let place = |id: &String, all: &[Loaded]| all.iter().position(|w| w.0.id() == *id);
        let list: Vec<Loaded> = if parts.is_empty() {
            waiting.pop().into_iter().collect()
        } else if parts.iter().all(|id| place(id, &waiting).is_some()) {
            parts.iter().filter_map(|id| place(id, &waiting).map(|i| waiting.swap_remove(i))).collect()
        } else {
            return Ok(());
        };
        let layer = Layer::new(list)?;
        if let Some(last) = self.layers().last() {
            last.next.set(Box::new(layer)).ok();
        }
        Ok(())
    }
    fn layers(&self) -> impl Iterator<Item = &Layer> {
        std::iter::successors(Some(&self.first), |l| l.next.get().map(|n| &**n))
    }
    pub fn packs(&self) -> impl Iterator<Item = &Pack> {
        self.layers().flat_map(|l| l.packs.iter())
    }
    fn has(&self, id: &str) -> bool {
        self.packs().any(|p| p.id() == id)
    }
    pub fn has_scene(&self, name: &str) -> bool {
        let own = format!("scene-{name}");
        let needs = |w: &&Wanted| !w.group.starts_with("scene-") || w.group == own;
        self.wanted.iter().filter(needs).all(|w| self.has(&w.id))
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
        let known = self.layers().filter_map(|l| l.get(n)).last().flatten();
        known.or_else(|| self.layers().filter_map(|l| l.any_case(n)).last().flatten())
    }
    fn find(&self, n: &str) -> io::Result<&File> {
        self.get(n).ok_or_else(|| missing(Path::new(n)))
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &File)> {
        self.under("").into_iter()
    }
    fn under(&self, pre: &str) -> Vec<(&String, &File)> {
        let all = || self.layers().flat_map(|l| l.under(pre));
        if self.first.next.get().is_none() {
            return all().collect();
        }
        let names: BTreeSet<&String> = all().map(|f| f.0).collect();
        names.into_iter().filter_map(|n| Some((n, self.get(n)?))).collect()
    }
    /// Namen der Dateien direkt in diesem Ordner
    pub fn list(&self, dir: &str) -> impl Iterator<Item = &str> {
        self.below(dir).filter(|k| !k.contains('/'))
    }
    /// Auch die in Unterordnern
    pub fn below(&self, dir: &str) -> impl Iterator<Item = &str> {
        let pre = if dir.is_empty() { String::new() } else { format!("{dir}/") };
        let all = self.under(&pre).into_iter();
        all.filter_map(move |(k, _)| k.strip_prefix(&pre))
    }

    pub fn read(&self, n: &str) -> io::Result<Vec<u8>> {
        let f = self.find(n)?;
        let size = usize::try_from(f.size).map_err(|_| {
            Error::new(ErrorKind::OutOfMemory, format!("{n} has {} bytes, that is too much for this computer", f.size))
        })?;
        let mut b = vec![0; size];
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
        let (p, start) = (&f.packs[v[0].pack as usize], v[0].offset);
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
        let p = &f.packs[a.pack as usize];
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
fn group(file: &str) -> &str {
    let stem = file.strip_suffix(".skp").unwrap_or(file);
    match stem.rsplit_once('.') {
        Some((name, part)) if part.parse::<u32>().is_ok() => name,
        _ => stem,
    }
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
