//! `--watch`: Quellen im Auge behalten und nach jedem Speichern noch einmal holen. Das neue Modell zeigt die laufende
//! Engine von selbst, denn sie beobachtet den Ordner des Spiels.
use super::{ALL, Opts, folder::walk, order, record, safe};
use anyhow::{Error, Result};
use skald_core::files::Workspace;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

/// So oft wird nachgesehen
const EVERY: Duration = Duration::from_millis(300);
/// So lange muss eine Datei gleich bleiben, dann ist sie fertig geschrieben
const QUIET: Duration = Duration::from_millis(400);

/// Woran man sieht, dass eine Datei neu ist: Zeit und Größe
type Stamp = (SystemTime, u64);
/// Datei → wem sie gehört: Name eines Imports, bei einem Ordner der Weg des Modells darin
type Files = BTreeMap<PathBuf, BTreeSet<String>>;

/// Was beobachtet wird
enum What {
    /// Alles, was in `imports.toml` steht
    All,
    Folder,
    File,
}
struct State {
    /// Stand, der schon im Spiel ist
    done: Option<Stamp>,
    now: Stamp,
    since: Instant,
}
#[derive(Default)]
struct Seen(BTreeMap<PathBuf, State>);

impl Seen {
    /// Welche Dateien sind neu und fertig geschrieben? `new`: Auch eine, die eben erst auftaucht, zählt
    fn changed(
        &mut self,
        files: &Files,
        new: bool,
        stamp: impl Fn(&Path) -> Option<Stamp>,
        t: Instant,
    ) -> BTreeSet<String> {
        self.0.retain(|p, _| files.contains_key(p));
        let mut out = BTreeSet::new();
        for (p, owners) in files {
            // Manche Programme löschen die alte Datei, bevor sie die neue schreiben
            let Some(now) = stamp(p) else { continue };
            let first = State { done: (!new).then_some(now), now, since: t };
            let s = self.0.entry(p.clone()).or_insert(first);
            if s.now != now {
                (s.now, s.since) = (now, t);
            }
            if s.done != Some(now) && now.1 > 0 && t.duration_since(s.since) >= QUIET {
                s.done = Some(now);
                out.extend(owners.iter().cloned());
            }
        }
        out
    }
}
fn stamp(p: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}
/// Dateien, die zu einer anderen gehören und sich ohne sie ändern
fn beside(p: &Path) -> Option<PathBuf> {
    let end = p.extension()?.to_string_lossy().to_lowercase();
    let with = [("obj", "mtl"), ("gltf", "bin")].into_iter().find(|w| w.0 == end)?;
    Some(p.with_extension(with.1))
}
fn list(dir: &Path, what: &What, file: &Path) -> Result<Files> {
    let mut out = Files::new();
    let mut add = |p: PathBuf, owner: String| {
        for p in beside(&p).into_iter().chain([p]) {
            out.entry(p).or_default().insert(owner.clone());
        }
    };
    match what {
        // Zu einer Datei auf einem anderen Laufwerk steht dort kein Weg
        What::All => record::load(dir)?
            .into_iter()
            .filter(|(_, r)| r.place.is_empty())
            .for_each(|(name, r)| add(dir.join(r.file), name)),
        What::File => add(file.into(), String::new()),
        What::Folder => {
            let mut all = vec![];
            walk(file, Path::new(""), 0, &mut all);
            let known = |p: &Path| {
                let end = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                skald_read::MODELS.iter().chain(&skald_read::MOTIONS).any(|e| *e == end)
            };
            for p in all.into_iter().filter(|p| known(p)) {
                add(file.join(&p), p.to_string_lossy().into_owned());
            }
        }
    }
    Ok(out)
}
fn failed(e: &Error) {
    println!("  Failed: {e:#}\n  It is tried again when the file is saved the next time");
}

pub fn run(root: &Workspace, dir: &Path, o: &Opts) -> Result<()> {
    let mut o = Opts { watch: false, ..o.clone() };
    let what = if o.file.as_os_str() == ALL {
        What::All
    } else {
        o = record::again(dir, &o)?.unwrap_or(o);
        if o.file.is_dir() { What::Folder } else { What::File }
    };
    let mut files = list(dir, &what, &o.file)?;
    let mut seen = Seen::default();
    // Was jetzt daliegt, holt der erste Durchgang. Was sich währenddessen ändert, fällt danach auf
    seen.changed(&files, false, stamp, Instant::now());
    if !matches!(what, What::All)
        && let Err(e) = safe(|| order(root, dir, &o, None))
    {
        if !o.file.exists() {
            return Err(e);
        }
        failed(&e);
    }
    let mut said = usize::MAX;
    loop {
        // Schreibt gerade jemand an `imports.toml`, gilt die Liste von vorhin
        files = list(dir, &what, &o.file).unwrap_or(files);
        let there = files.keys().filter(|p| p.exists()).count();
        if there != said {
            said = there;
            let s = if there == 1 { "file" } else { "files" };
            println!("\nWatching {there} {s}. What you save is imported again. Ctrl+C ends this");
        }
        let new = seen.changed(&files, matches!(what, What::Folder), stamp, Instant::now());
        match what {
            What::All => {
                for name in &new {
                    println!("\n{name}");
                    let done = safe(|| order(root, dir, &record::repeat(dir, name, &o)?, None));
                    done.unwrap_or_else(|e| failed(&e));
                }
            }
            _ if new.is_empty() => {}
            What::Folder => {
                let only: BTreeSet<PathBuf> = new.iter().map(PathBuf::from).collect();
                safe(|| order(root, dir, &o, Some(&only))).unwrap_or_else(|e| failed(&e));
            }
            What::File => safe(|| order(root, dir, &o, None)).unwrap_or_else(|e| failed(&e)),
        }
        std::thread::sleep(EVERY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn files(all: &[&str]) -> Files {
        all.iter().map(|p| (PathBuf::from(p), BTreeSet::from([p.to_string()]))).collect()
    }
    #[test]
    fn a_file_counts_when_it_is_written() {
        let (mut s, t) = (Seen::default(), Instant::now());
        let at = |ms: u64| t + Duration::from_millis(ms);
        let size = |n: u64| move |_: &Path| (n > 0).then_some((SystemTime::UNIX_EPOCH, n));
        let a = files(&["a"]);
        assert!(s.changed(&a, false, size(5), at(0)).is_empty() && s.changed(&a, false, size(5), at(900)).is_empty());
        // Sie wächst noch, ist einen Moment lang weg und liegt dann ruhig da
        assert!(s.changed(&a, false, size(7), at(1000)).is_empty());
        assert!(s.changed(&a, false, size(9), at(1300)).is_empty());
        assert!(s.changed(&a, false, size(0), at(1500)).is_empty());
        assert_eq!(s.changed(&a, false, size(9), at(1800)).len(), 1);
        assert!(s.changed(&a, false, size(9), at(2900)).is_empty(), "once is enough");
        // In einem Ordner zählt auch, was dazukommt
        let b = files(&["a", "b"]);
        assert!(s.changed(&b, true, size(9), at(3000)).is_empty());
        assert_eq!(s.changed(&b, true, size(9), at(3500)), BTreeSet::from(["b".to_string()]));
    }
    #[test]
    fn the_materials_of_an_obj_belong_to_it() {
        let of = |p: &str| list(Path::new("."), &What::File, Path::new(p)).unwrap().into_keys().collect::<Vec<_>>();
        assert_eq!(of("x/Chair.OBJ"), [PathBuf::from("x/Chair.OBJ"), "x/Chair.mtl".into()]);
        assert_eq!(of("x/chair.glb"), [PathBuf::from("x/chair.glb")]);
    }
}
