//! Der eine Weg, auf dem die Engine Dateien liest. Im Projekt sind es lose Dateien auf der Platte. Ein fertiges Spiel
//! hängt seine Pakete (`*.skp`) einmal beim Start ein, danach finden dieselben Pfade ihren Inhalt darin.
//! Alles ist von beliebig vielen Threads zugleich benutzbar, beim Lesen wartet keiner auf einen anderen.
mod disk;
mod format;
mod layer;
mod manifest;
mod names;
mod pack;
mod packs;
pub mod personal;
mod replace;
mod stream;
pub mod user;
mod workspace;
mod write;

#[cfg(test)]
mod tests;

pub use format::{BLOCK, Entry, is_pack};
pub use layer::File;
pub use manifest::{MANIFEST, Manifest, PackId, own_pack, seal};
pub use names::{check_name, place, stays, within};
pub use pack::{Bytes, Pack};
pub use packs::Packs;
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

/// Pakete eines fertigen Spiels einhängen. Ab jetzt kommt alles unter ihrem Ordner nur noch aus ihnen.
pub fn mount(p: Packs) -> anyhow::Result<()> {
    PACKS.set(p).map_err(|_| anyhow::anyhow!("The game's pack files are already open"))
}
pub fn add(pack: (Pack, Vec<Entry>)) -> anyhow::Result<()> {
    let packs = PACKS.get().ok_or_else(|| anyhow::anyhow!("The game's pack files are not open yet"))?;
    packs.add(pack)
}
pub fn has_scene(name: &str) -> bool {
    PACKS.get().is_none_or(|p| p.has_scene(name))
}
/// Ab jetzt läuft ein fertiges Spiel aus `skald build`, mit Paketen oder mit losen Dateien: Alles ist aufbereitet und
/// geprüft, Werkzeuge dafür gibt es hier nicht
pub fn finish() {
    FINISHED.store(true, Ordering::Relaxed);
}
/// Läuft ein fertiges Spiel?
pub fn finished() -> bool {
    FINISHED.load(Ordering::Relaxed)
}
/// Zuständige Pakete und der Name darin, `None` für lose Dateien
fn inside(p: &Path) -> Option<(&'static Packs, String)> {
    let k = PACKS.get()?;
    Some((k, k.name(p)?))
}
fn missing(p: &Path) -> Error {
    Error::new(ErrorKind::NotFound, format!("{} is missing", p.display()))
}
/// Fehler der Platte um den Namen der Datei ergänzen
fn named(p: &Path) -> impl Fn(Error) -> Error {
    move |e| match e.kind() {
        ErrorKind::NotFound => missing(p),
        k => Error::new(k, format!("{} cannot be read: {e}", p.display())),
    }
}

/// Ganze Datei. Fehler nennen sie, `ErrorKind::NotFound` heißt: es gibt sie nicht.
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
/// Nur `len` Bytes ab `offset`, z. B. eine einzelne Mip-Stufe. Reicht der Bereich über das Ende, ist das ein Fehler.
pub fn read_range(p: impl AsRef<Path>, offset: u64, len: usize) -> Result<Vec<u8>> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.read_range(&n, offset, len),
        None => {
            let mut b = vec![0; len];
            std::fs::File::open(p).and_then(|f| disk::read_at(&f, &mut b, offset)).map_err(named(p))?;
            Ok(b)
        }
    }
}
/// Zum Lesen der Reihe nach, mit `Seek`, ohne die ganze Datei im Speicher
pub fn open(p: impl AsRef<Path>) -> Result<Stream<'static>> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.stream(&n),
        None => std::fs::File::open(p).map(Stream::Disk).map_err(named(p)),
    }
}
/// Größe in Bytes
pub fn size(p: impl AsRef<Path>) -> Result<u64> {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.get(&n).map(|f| f.size).ok_or_else(|| missing(p)),
        None => std::fs::metadata(p).map(|m| m.len()).map_err(named(p)),
    }
}
/// Gibt es diese Datei? Ordner zählen nicht.
pub fn exists(p: impl AsRef<Path>) -> bool {
    let p = p.as_ref();
    match inside(p) {
        Some((k, n)) => k.get(&n).is_some(),
        None => p.is_file(),
    }
}
/// Name neben dieser Datei, den sonst niemand benutzt: erst dorthin schreiben, dann umbenennen. Mit einem festen Namen
/// nähmen zwei Spiele, die zugleich dasselbe aufbereiten, einander die Datei weg.
pub fn beside(p: impl AsRef<Path>) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let own = if disk::HERE { std::process::id() } else { 0 };
    p.as_ref().with_extension(format!("{own}-{}.tmp", NEXT.fetch_add(1, Ordering::Relaxed)))
}
/// Dateien direkt in diesem Ordner, sortiert. Leer, wenn es ihn nicht gibt.
pub fn list(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let dir = dir.as_ref();
    if let Some((k, n)) = inside(dir) {
        return k.list(&n).map(|f| dir.join(f)).collect();
    }
    on_disk(dir)
}
/// Alle Dateien in diesem Ordner und seinen Unterordnern, sortiert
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
