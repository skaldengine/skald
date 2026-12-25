//! Alle Klänge eines Spiels nach Namen. Ein eigener Thread liest und entpackt sie, das Spiel wartet nie darauf.
//! `name_1`, `name_2` … sind Fassungen desselben Klangs.
use super::{KINDS, Source};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, Sender, channel},
};

/// Liest eine ganze Datei. Kommt vom Spiel, damit Pakete genauso gehen wie lose Dateien
pub type Read = fn(&Path) -> std::io::Result<Vec<u8>>;

enum Slot {
    /// Wird erst geladen, wenn ihn jemand braucht
    Idle,
    Waiting,
    Ready(Source),
    Broken,
}
struct File {
    path: PathBuf,
    slot: Slot,
}
/// Sprache hat keine Fassungen, dort gehört die Nummer zum Namen, und geladen wird sie erst beim Sprechen
fn is_speech(p: &Path) -> bool {
    p.parent().is_some_and(|d| d.ends_with("speech"))
}
struct Order {
    round: usize,
    file: usize,
    path: PathBuf,
}

pub struct Library {
    names: BTreeMap<String, Vec<usize>>,
    files: Vec<File>,
    /// Stand der Liste. Antworten auf ältere Aufträge gelten nicht mehr
    round: usize,
    read: Read,
    tx: Sender<Order>,
    rx: Receiver<(Order, Option<Source>)>,
    missing: HashSet<String>,
}
/// Name ohne die Nummer seiner Fassung
fn base(stem: &str) -> &str {
    match stem.rsplit_once('_') {
        Some((n, k)) if !n.is_empty() && k.parse::<u32>().is_ok() => n,
        _ => stem,
    }
}
fn load(read: Read, p: &Path) -> Option<Source> {
    // Stürzt ein Entpacker ab, darf er den Thread nicht mitnehmen: Alle späteren Klänge kämen nie
    let unpack = |b: Vec<u8>| {
        let r = std::panic::catch_unwind(move || Source::new(b));
        r.unwrap_or_else(|_| Err(anyhow::anyhow!("its content is damaged")))
    };
    let r = read(p).map_err(anyhow::Error::from).and_then(unpack);
    r.inspect_err(|e| log::warn!("The sound {} cannot be read: {e:#}", p.display())).ok()
}
impl Library {
    pub fn new(read: Read) -> Self {
        let (tx, orders) = channel::<Order>();
        let (back, rx) = channel();
        let work = move || {
            for o in orders {
                let s = load(read, &o.path);
                if back.send((o, s)).is_err() {
                    break;
                }
            }
        };
        if let Err(e) = std::thread::Builder::new().name("sounds".into()).spawn(work) {
            log::warn!("Sounds cannot be loaded: {e}");
        }
        Self { names: BTreeMap::new(), files: vec![], round: 0, read, tx, rx, missing: HashSet::new() }
    }
    /// Neue Liste, Ordner für Ordner. Gibt es einen Namen in mehreren, zählt der erste.
    pub fn fill(&mut self, dirs: &[Vec<PathBuf>]) {
        (self.names, self.files, self.round) = (BTreeMap::new(), vec![], self.round + 1);
        self.missing.clear();
        for d in dirs {
            for (n, all) in sort(d) {
                if self.names.contains_key(&n) {
                    continue;
                }
                let first = self.files.len();
                self.names.insert(n, (first..first + all.len()).collect());
                self.files.extend(all.into_iter().map(|path| File { path, slot: Slot::Idle }));
            }
        }
    }
    /// Alles im Hintergrund laden
    pub fn order_all(&mut self) {
        (0..self.files.len())
            .filter(|i| !is_speech(&self.files[*i].path))
            .collect::<Vec<_>>()
            .into_iter()
            .for_each(|i| self.order(i));
    }
    fn order(&mut self, file: usize) {
        let f = &mut self.files[file];
        if matches!(f.slot, Slot::Idle) {
            f.slot = Slot::Waiting;
            let _ = self.tx.send(Order { round: self.round, file, path: f.path.clone() });
        }
    }
    /// Eine einzelne Datei unter eigenem Namen
    pub fn add(&mut self, name: &str, path: &Path) {
        if !self.names.contains_key(name) {
            self.names.insert(name.into(), vec![self.files.len()]);
            self.files.push(File { path: path.into(), slot: Slot::Idle });
        }
    }
    /// Der Speicher wird frei, sobald ihn niemand mehr spielt
    pub fn forget(&mut self, name: &str) {
        for i in self.names.get(name).into_iter().flatten() {
            if matches!(self.files[*i].slot, Slot::Ready(_) | Slot::Waiting) {
                self.files[*i].slot = Slot::Idle;
            }
        }
    }
    /// Fertiges übernehmen
    pub fn poll(&mut self) {
        while let Ok((o, s)) = self.rx.try_recv() {
            if o.round == self.round && matches!(self.files[o.file].slot, Slot::Waiting) {
                self.files[o.file].slot = s.map_or(Slot::Broken, Slot::Ready);
            }
        }
    }
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.names.keys()
    }
    pub fn has(&self, n: &str) -> bool {
        self.names.contains_key(n)
    }
    /// So viele Fassungen gibt es. Einen fehlenden Klang meldet das einmal
    pub fn versions(&mut self, n: &str) -> usize {
        let k = self.names.get(n).map_or(0, |v| v.len());
        if k == 0 && self.missing.insert(n.into()) {
            log::warn!("Sound '{n}' is missing (sounds/{n}.wav in the game or in cache/art)");
        }
        k
    }
    /// Eine Fassung. `wait`: jetzt laden, falls sie noch nicht da ist. Sonst kommt `None`
    pub fn get(&mut self, n: &str, k: usize, wait: bool) -> Option<Source> {
        let i = *self.names.get(n)?.get(k)?;
        if !wait {
            self.order(i);
        }
        let f = &mut self.files[i];
        if wait && matches!(f.slot, Slot::Idle | Slot::Waiting) {
            f.slot = load(self.read, &f.path).map_or(Slot::Broken, Slot::Ready);
        }
        match &f.slot {
            Slot::Ready(s) => Some(s.clone()),
            _ => None,
        }
    }
    /// Kommt diese Fassung nie? Sie ist nicht zu lesen, oder es gibt sie nach dem Neuladen nicht mehr
    pub fn is_broken(&self, n: &str, k: usize) -> bool {
        self.file(n, k).is_none_or(|f| matches!(f.slot, Slot::Broken))
    }
    /// Dauer in Sekunden, sobald sie geladen ist
    pub fn secs(&self, n: &str, k: usize) -> Option<f32> {
        if let Slot::Ready(s) = &self.file(n, k)?.slot { Some(s.secs()) } else { None }
    }
    fn file(&self, n: &str, k: usize) -> Option<&File> {
        self.files.get(*self.names.get(n)?.get(k)?)
    }
    /// Klänge, davon geladen, und ihr Platz im Speicher in Bytes
    pub fn stock(&self) -> (usize, usize, usize) {
        let ready = self.files.iter().filter_map(|f| if let Slot::Ready(s) = &f.slot { Some(s) } else { None });
        let (n, b) = ready.fold((0, 0), |(n, b), s| (n + 1, b + s.size()));
        (self.files.len(), n, b)
    }
}
/// Dateien nach Klang und Nummer. Derselbe Klang in zwei Formaten zählt einmal
fn sort(files: &[PathBuf]) -> BTreeMap<String, Vec<PathBuf>> {
    let mut all: BTreeMap<(String, u32, String), (usize, PathBuf)> = BTreeMap::new();
    for p in files {
        let kind = p.extension().and_then(|x| KINDS.iter().position(|k| x.eq_ignore_ascii_case(k)));
        let (Some(kind), Some(stem)) = (kind, p.file_stem().and_then(|s| s.to_str())) else { continue };
        if stem.starts_with('.') {
            continue;
        }
        let n = if is_speech(p) { stem } else { base(stem) };
        let k = stem.rsplit_once('_').and_then(|(_, k)| k.parse().ok()).unwrap_or(0);
        let e = all.entry((n.into(), k, stem.into())).or_insert((kind, p.clone()));
        if kind < e.0 {
            *e = (kind, p.clone());
        }
    }
    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for ((n, ..), (_, p)) in all {
        out.entry(n).or_default().push(p);
    }
    out
}
/// Nur die Namen
pub fn names_in(files: &[PathBuf]) -> Vec<String> {
    sort(files).into_keys().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_belong_together_and_formats_count_once() {
        let f = ["a_1.wav", "a_2.wav", "a_2.opus", "a_10.ogg", "b.ogg", "c_d.wav", "x.txt", "speech/a_1.ogg"]
            .map(PathBuf::from);
        let s = sort(&f);
        let names: Vec<_> = s.keys().map(|k| k.as_str()).collect();
        assert_eq!(names, ["a", "a_1", "b", "c_d"]);
        assert_eq!(s["a"], ["a_1.wav", "a_2.wav", "a_10.ogg"].map(PathBuf::from));
    }
}
