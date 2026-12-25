//! Spielstände auf der Platte: eine Datei je Platz (`file`), nebenher geschrieben. Ohne Ordner (Bots, Prüfungen) bleibt
//! alles im Speicher.
use super::file::{Head, Slot, Store, pack, read, write};
use anyhow::{Context, Result, bail, ensure};
use skald_render::Sheet;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{Sender, channel},
    },
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
pub struct Saves {
    dir: Mutex<Option<PathBuf>>,
    all: Mutex<BTreeMap<String, Slot>>,
    /// Plätze, deren Datei sich nicht mehr lesen lässt, auch nicht die Fassung davor
    broken: Mutex<BTreeSet<String>>,
    writer: Mutex<Option<Sender<Job>>>,
    /// Der letzte Spielstand kam nicht auf die Platte: voll oder schreibgeschützt
    failed: Arc<AtomicBool>,
    /// Kleine Bilder für die Auswahl
    pictures: Mutex<BTreeMap<String, Arc<Sheet>>>,
    /// Was der Spieler über alle Spielstände hinweg behält, siehe `profile`
    pub(super) profile: Mutex<Store>,
    /// Beim Nachspielen wird nichts überschrieben
    pub(super) hush: AtomicBool,
}
pub(super) enum Job {
    Write(PathBuf, String),
    Picture(PathBuf, [u32; 2], Vec<u8>),
    Delete(Vec<PathBuf>),
    /// Meldet, wenn alles davor erledigt ist
    Done(Sender<()>),
}

/// Namen, die auf jeder Platte gehen
fn check(slot: &str) -> Result<()> {
    let good = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let ok = !slot.is_empty() && slot.len() <= 40 && slot.chars().all(good);
    ensure!(ok, "save slot '{slot}': use up to 40 letters, digits, - and _");
    Ok(())
}
/// Solange es lebt, wird nichts überschrieben
pub struct Quiet<'a>(&'a Saves);
impl Drop for Quiet<'_> {
    fn drop(&mut self) {
        self.0.hush.store(false, Ordering::Relaxed);
    }
}
impl Saves {
    pub fn quiet(&self) -> Quiet<'_> {
        self.hush.store(true, Ordering::Relaxed);
        Quiet(self)
    }
    /// Ordner öffnen und alle Spielstände lesen
    pub fn open(&self, dir: &Path) {
        let (mut all, mut broken) = (BTreeMap::new(), BTreeSet::new());
        for p in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            // Auch wenn nur der Rückhalt übrig ist
            let main = p.with_extension("save");
            let ours = p.extension().is_some_and(|x| x == "save" || x == "bak") && !all.contains_key(&stem);
            if ours && check(&stem).is_ok() {
                match read(&main) {
                    Ok(mut s) => {
                        s.head.slot.clone_from(&stem);
                        all.insert(stem, s);
                    }
                    Err(e) => {
                        log::warn!("{e:#}");
                        broken.insert(stem);
                    }
                }
            }
        }
        let picture = |n: &String| {
            let (size, px) = skald_asset::picture(&std::fs::read(dir.join(format!("{n}.png"))).ok()?).ok()?;
            Some((n.clone(), Arc::new(Sheet::picture(size, px))))
        };
        *self.pictures.lock().unwrap() = all.keys().filter_map(picture).collect();
        *self.all.lock().unwrap() = all;
        *self.broken.lock().unwrap() = broken;
        self.open_profile(dir);
        *self.dir.lock().unwrap() = Some(dir.into());
    }
    pub fn dir(&self) -> Option<PathBuf> {
        self.dir.lock().unwrap().clone()
    }
    /// Bild zum Spielstand ablegen, RGBA
    pub fn set_picture(&self, slot: &str, size: [u32; 2], px: Vec<u8>) {
        self.pictures.lock().unwrap().insert(slot.into(), Arc::new(Sheet::picture(size, px.clone())));
        if let Some(d) = self.dir() {
            self.send(Job::Picture(d.join(format!("{slot}.png")), size, px));
        }
    }
    pub fn picture(&self, slot: &str) -> Option<Arc<Sheet>> {
        self.pictures.lock().unwrap().get(slot).cloned()
    }
    /// Neueste zuerst
    pub fn list(&self) -> Vec<Head> {
        let mut v: Vec<Head> = self.all.lock().unwrap().values().map(|s| s.head.clone()).collect();
        v.sort_by_key(|h| std::cmp::Reverse((h.when, h.count)));
        v
    }
    /// Plätze mit einer Datei, die sich nicht lesen lässt
    pub fn damaged(&self) -> Vec<String> {
        self.broken.lock().unwrap().iter().cloned().collect()
    }
    /// Ging das letzte Schreiben schief? Das Spiel läuft weiter, der Spieler sollte es wissen
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }
    pub fn load(&self, slot: &str) -> Result<(Head, Store)> {
        let all = self.all.lock().unwrap();
        let have = || all.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
        let s = all.get(slot).with_context(|| format!("there is no save '{slot}'. Available: {}", have()))?;
        // Die Datei kann von irgendwem sein
        let known = crate::net::plain(&s.head.scene);
        ensure!(known, "the save '{slot}' names a scene outside of the folder of the game: '{}'", s.head.scene);
        Ok((s.head.clone(), s.store.clone()))
    }
    /// Zeit und Nummer trägt die Engine ein. Geschrieben wird auf einem eigenen Thread
    pub fn write(&self, slot: &str, mut head: Head, store: Store) -> Result<()> {
        check(slot)?;
        let mut all = self.all.lock().unwrap();
        if self.hush.load(Ordering::Relaxed) && all.contains_key(slot) {
            return Ok(());
        }
        let twin = |k: &&String| k.eq_ignore_ascii_case(slot);
        if !all.contains_key(slot)
            && let Some(old) = all.keys().find(twin)
        {
            bail!(
                "save slot '{slot}': there is '{old}' already. On many computers both are the same file, take another"
            );
        }
        head.slot = slot.into();
        head.when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        head.count = all.values().map(|s| s.head.count).max().unwrap_or(0) + 1;
        let s = Slot { head, store };
        if let Some(d) = self.dir() {
            let t = pack(&s)?;
            self.send(Job::Write(d.join(format!("{slot}.save")), t));
        }
        all.insert(slot.into(), s);
        self.broken.lock().unwrap().remove(slot);
        Ok(())
    }
    pub fn delete(&self, slot: &str) -> bool {
        if self.hush.load(Ordering::Relaxed) {
            return false;
        }
        let had = self.broken.lock().unwrap().remove(slot) | self.all.lock().unwrap().remove(slot).is_some();
        self.pictures.lock().unwrap().remove(slot);
        if let Some(d) = self.dir().filter(|_| had) {
            self.send(Job::Delete(["save", "bak", "png"].map(|x| d.join(format!("{slot}.{x}"))).to_vec()));
        }
        had
    }
    /// Warten, bis alles auf der Platte ist
    pub fn finish(&self) {
        let (tx, rx) = channel();
        if self.writer.lock().unwrap().as_ref().is_some_and(|w| w.send(Job::Done(tx)).is_ok()) {
            let _ = rx.recv();
        }
    }
    pub(super) fn send(&self, j: Job) {
        let mut w = self.writer.lock().unwrap();
        let tx = w.get_or_insert_with(|| {
            let (tx, rx) = channel::<Job>();
            let failed = self.failed.clone();
            let work = move || rx.into_iter().for_each(|j| run(j, &failed));
            if let Err(e) = std::thread::Builder::new().name("saves".into()).spawn(work) {
                log::error!("saving: {e}");
            }
            tx
        });
        if tx.send(j).is_err() {
            log::error!("The save file could not be written: the writer has stopped");
        }
    }
}
fn run(j: Job, failed: &AtomicBool) {
    match j {
        Job::Write(p, t) => {
            let r = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| write(&p, &t));
            failed.store(r.is_err(), Ordering::Relaxed);
            if let Err(e) = r {
                log::error!("The save file {} could not be written: {e}", p.display());
            }
        }
        Job::Picture(p, size, px) => {
            let r = skald_asset::png(size, &px).and_then(|b| Ok(std::fs::write(&p, b)?));
            if let Err(e) = r {
                log::warn!("The picture {} could not be written: {e:#}", p.display());
            }
        }
        Job::Delete(l) => l.iter().for_each(|p| drop(std::fs::remove_file(p))),
        Job::Done(tx) => drop(tx.send(())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn store(n: i32) -> Store {
        serde_json::json!({"gold": n, "_world": {"a": {"b": {"pos": [1.5, 0.1, 2.0]}}}}).as_object().unwrap().clone()
    }
    #[test]
    fn slots_that_differ_only_in_capitals_are_refused() {
        let s = Saves::default();
        s.write("Anna", Head::default(), store(1)).unwrap();
        let e = s.write("anna", Head::default(), store(2)).unwrap_err().to_string();
        assert!(e.contains("'Anna' already"), "{e}");
        s.write("Anna", Head::default(), store(3)).unwrap();
        s.write("ben", Head::default(), store(4)).unwrap();
        assert_eq!((s.load("Anna").unwrap().1, s.list().len()), (store(3), 2));
        s.delete("Anna");
        s.write("anna", Head::default(), store(5)).unwrap();
    }
    #[test]
    fn damaged_files_fall_back_to_the_version_before() {
        let d = std::env::temp_dir().join(format!("skald_saves_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let s = Saves::default();
        s.open(&d);
        s.write("one", Head { name: "Camp".into(), ..Default::default() }, store(1)).unwrap();
        s.write("one", Head::default(), store(2)).unwrap();
        s.finish();
        let again = |want: i32| {
            let s = Saves::default();
            s.open(&d);
            assert_eq!(s.load("one").unwrap().1, store(want));
        };
        again(2);
        let p = d.join("one.save");
        let t = std::fs::read_to_string(&p).unwrap();
        std::fs::write(&p, t.replace("\"gold\":2", "\"gold\":9")).unwrap();
        again(1);
        std::fs::write(&p, &t[..t.len() / 2]).unwrap();
        again(1);
        // Gar nicht mehr zu lesen: Das Spiel kann es sagen, statt den Platz für leer zu halten
        std::fs::write(d.join("two.save"), "nothing").unwrap();
        let other = Saves::default();
        other.open(&d);
        assert_eq!(other.damaged(), ["two"]);
        assert!(other.load("two").is_err() && other.list().len() == 1);
        assert!(other.delete("two") && other.damaged().is_empty());
        other.finish();
        // Weg ist weg
        s.delete("one");
        s.finish();
        assert!(std::fs::read_dir(&d).unwrap().next().is_none());
        assert!(!s.failed());
        // Wo ein Ordner liegt, geht keine Datei hin
        std::fs::create_dir(d.join("one.tmp")).unwrap();
        s.write("one", Head::default(), store(3)).unwrap();
        s.finish();
        assert!(s.failed());
        assert!(s.write("../x", Head::default(), store(1)).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
