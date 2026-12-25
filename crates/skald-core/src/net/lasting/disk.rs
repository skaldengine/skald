//! Der Ordner einer Welt: `world.save`, je Mensch eine Datei in `players/`, der Schlüssel des Servers. Geschrieben wird
//! auf einem eigenen Thread.
//!
//! Die Welt und die Leute darin gehören zusammen: Hat jemand etwas aus einer Truhe genommen, darf es nach einem Absturz
//! nicht in beiden liegen und nicht in keinem. Darum trägt jede Datei die Nummer der Sicherung, die Leute kommen zuerst
//! und die Welt zuletzt. Was eine höhere Nummer hat als die Welt, wurde nicht mehr fertig, und seine Fassung davor gilt.
use super::people::Person;
use crate::save::{Album, Head, Shot, Slot, backup, pack, pack_raw, read, unpack, write};
use anyhow::{Context, Result, anyhow, ensure};
use skald_net::{
    door::Who,
    secret::{Key, Pair, spell, unspell, unspell_key},
};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{Sender, channel},
    },
    thread::JoinHandle,
    time::Duration,
};

/// Eine Sicherung
pub struct Parcel {
    pub head: Head,
    pub shot: Shot,
    pub people: Vec<(Who, Person)>,
}
#[derive(Default)]
struct Told {
    busy: bool,
    /// Die letzte Sicherung ging schief, und wer darin war
    failed: Option<(String, Vec<Who>)>,
    /// Dauer der letzten in Sekunden, für `net.stats()`
    took: f64,
}
pub struct Den {
    dir: PathBuf,
    /// Solange es sie gibt, öffnet kein zweites Programm diese Welt
    _lock: File,
    to: Option<Sender<Parcel>>,
    thread: Option<JoinHandle<()>>,
    told: Arc<Mutex<Told>>,
}
/// Was beim Öffnen da ist
pub struct Found {
    pub world: Option<Slot>,
    pub people: BTreeMap<Who, Person>,
    /// Höchste Nummer einer Sicherung
    pub count: u64,
    pub pair: Pair,
}
fn world(dir: &Path) -> PathBuf {
    dir.join("world.save")
}
fn players(dir: &Path) -> PathBuf {
    dir.join("players")
}
impl Den {
    pub fn open(dir: &Path) -> Result<(Self, Found)> {
        let at = || dir.display();
        fs::create_dir_all(players(dir)).with_context(|| format!("the world folder {} cannot be made", at()))?;
        let lock = OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("world.lock"));
        let lock = lock.with_context(|| format!("the world folder {} cannot be written", at()))?;
        ensure!(lock.try_lock().is_ok(), "the world in {} already runs in another program, close that first", at());
        let p = world(dir);
        let old = if p.exists() || backup(&p).exists() { Some(read(&p)?) } else { None };
        // Ohne Welt gelten alle: Wer `world.save` löscht, will eine neue Welt mit denselben Leuten
        let limit = old.as_ref().map_or(u64::MAX, |w| w.head.count);
        let (people, most) = load(dir, limit)?;
        let count = old.as_ref().map_or(most, |w| w.head.count);
        let found = Found { world: old, people, count, pair: pair(&dir.join("server.key"))? };
        let told = Arc::new(Mutex::new(Told::default()));
        let (tx, rx) = channel::<Parcel>();
        let (tell, home) = (told.clone(), dir.to_path_buf());
        let work = move || {
            let mut desk = Desk { dir: home, album: Album::default(), done: limit, torn: false };
            for p in rx {
                let begin = std::time::Instant::now();
                let who: Vec<Who> = p.people.iter().map(|p| p.0).collect();
                let failed = desk.keep(p).err().map(|e| (format!("{e:#}"), who));
                if let Some((e, _)) = &failed {
                    log::error!("The world could not be saved, it is tried again: {e}");
                }
                let took = begin.elapsed().as_secs_f64();
                *tell.lock().unwrap_or_else(PoisonError::into_inner) = Told { busy: false, failed, took };
            }
        };
        let thread = std::thread::Builder::new().name("world".into()).spawn(work)?;
        Ok((Self { dir: dir.into(), _lock: lock, to: Some(tx), thread: Some(thread), told }, found))
    }
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    fn told(&self) -> std::sync::MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn is_busy(&self) -> bool {
        self.told().busy
    }
    pub fn took(&self) -> f64 {
        self.told().took
    }
    /// Wessen Dateien noch einmal geschrieben werden müssen
    pub fn failed(&self) -> Option<(String, Vec<Who>)> {
        self.told().failed.take()
    }
    pub fn send(&self, p: Parcel) {
        self.told().busy = true;
        if self.to.as_ref().is_none_or(|t| t.send(p).is_err()) {
            let failed = Some(("the thread that writes has stopped".to_string(), vec![]));
            *self.told() = Told { failed, ..Default::default() };
            log::error!("The world could not be saved: the thread that writes has stopped, start the server again");
        }
    }
    pub fn finish(&self) -> Result<()> {
        self.wait();
        ensure!(!self.is_busy(), "the thread that writes has stopped");
        self.failed().map_or(Ok(()), |f| Err(anyhow!(f.0)))
    }
    /// Warten, bis alles auf der Platte ist
    pub fn wait(&self) {
        while self.is_busy() && self.thread.as_ref().is_some_and(|t| !t.is_finished()) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
impl Drop for Den {
    fn drop(&mut self) {
        drop(self.to.take());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
/// Am anderen Ende
struct Desk {
    dir: PathBuf,
    album: Album,
    /// Nummer der letzten vollständigen Sicherung
    done: u64,
    /// Die letzte blieb auf halbem Weg stehen
    torn: bool,
}
impl Desk {
    fn keep(&mut self, p: Parcel) -> Result<()> {
        // Erst die Texte: Geht dabei etwas schief, ist auf der Platte noch nichts geschehen
        let count = p.head.count;
        let all = self.album.write(p.shot)?;
        let one = |(who, person): &(Who, Person)| -> Result<_> {
            let name = spell(who);
            let store = match serde_json::to_value(person)? {
                serde_json::Value::Object(m) => m,
                _ => Default::default(),
            };
            let (scene, version) = (person.place.as_ref().map(|p| p.scene.clone()), p.head.version);
            let head = Head {
                slot: name.clone(),
                name: person.name.clone(),
                scene: scene.unwrap_or_default(),
                played: person.played,
                when: p.head.when,
                count,
                version,
                game_version: p.head.game_version.clone(),
                ..Default::default()
            };
            Ok((players(&self.dir).join(format!("{name}.save")), pack(&Slot { head, store })?))
        };
        let people = p.people.iter().map(one).collect::<Result<Vec<_>>>()?;
        let text = pack_raw(&p.head, &all)?;
        if self.torn {
            load(&self.dir, self.done)?;
        }
        self.torn = true;
        for (at, t) in people {
            write(&at, &t).with_context(|| at.display().to_string())?;
        }
        let at = world(&self.dir);
        write(&at, &text).with_context(|| at.display().to_string())?;
        (self.done, self.torn) = (count, false);
        Ok(())
    }
}
/// Alle Leute, und was nach der Sicherung `limit` begonnen und nicht fertig wurde, rückgängig gemacht. Dazu die höchste
/// Nummer
fn load(dir: &Path, limit: u64) -> Result<(BTreeMap<Who, Person>, u64)> {
    let (mut all, mut most) = (BTreeMap::new(), 0);
    let files = fs::read_dir(players(dir))?.flatten().map(|e| e.path());
    let mut stems: Vec<PathBuf> = files
        .filter(|p| p.extension().is_some_and(|x| x == "save" || x == "bak"))
        .map(|p| p.with_extension("save"))
        .collect();
    stems.sort();
    stems.dedup();
    for p in stems {
        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let Some(who) = unspell(&name).and_then(|w| Who::try_from(w).ok()) else { continue };
        let slot = |p: &Path| fs::read_to_string(p).ok().and_then(|t| unpack(&t).ok());
        let fits = |s: &Slot| s.head.count <= limit;
        let main = slot(&p);
        let good = match main.as_ref().filter(|s| fits(*s)) {
            Some(s) => Some(s.clone()),
            None => {
                let old = slot(&backup(&p)).filter(fits);
                if old.is_some() {
                    skald_files::replace(&backup(&p), &p)?;
                } else if main.is_some() {
                    // Zum ersten Mal da, als es geschah: Diese Welt kennt ihn noch nicht
                    fs::remove_file(&p)?;
                } else {
                    log::warn!("{} is damaged and there is no good copy, this player starts anew", p.display());
                }
                old
            }
        };
        let Some(s) = good else { continue };
        most = most.max(s.head.count);
        match serde_json::from_value(serde_json::Value::Object(s.store)) {
            Ok(p) => drop(all.insert(who, Person { version: s.head.version, ..p })),
            Err(e) => log::warn!("{}: {e}, this player starts anew", p.display()),
        }
    }
    Ok((all, most))
}
/// Das Schlüsselpaar des Servers. Bleibt es dasselbe, gelten Einladungen weiter, und jeder ist wiederzuerkennen
fn pair(p: &Path) -> Result<Pair> {
    let hint = || format!("{} cannot be read. With another key the server would know nobody any more", p.display());
    if p.exists() {
        let t = fs::read_to_string(p).with_context(hint)?;
        let keys: Vec<Key> = t.split_whitespace().filter_map(unspell_key).collect();
        let [private, public] = keys[..] else { anyhow::bail!("{}: it is damaged", hint()) };
        return Ok(Pair { private, public });
    }
    let new = Pair::new();
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(p).with_context(|| format!("{} cannot be written", p.display()))?;
    f.write_all(format!("{}\n{}\n", spell(&new.private), spell(&new.public)).as_bytes())?;
    f.sync_all()?;
    Ok(new)
}

#[cfg(test)]
mod tests;
