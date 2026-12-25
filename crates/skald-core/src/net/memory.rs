//! Plätze auf Servern, von denen sich dieses Programm nie verabschiedet hat. Mit ihrem Geheimnis findet es nach einem
//! Absturz zurück. Jedes laufende Programm hält seine Datei verschlossen: Was offen liegt, gehört niemandem mehr.
use crate::save::Saves;
use skald_net::secret::{Key, random, spell, unspell, unspell_key};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

/// Schlüssel des Servers und Geheimnis des Platzes
pub type Place = (Key, [u8; 16]);
/// Länger hält kein Server einen Platz frei
const OLD: Duration = Duration::from_secs(24 * 3600);

pub struct Memory {
    saves: Arc<Saves>,
    held: Option<(Place, PathBuf, File)>,
    /// Woran Server mit einer bleibenden Welt diesen Menschen erkennen, und die Datei, in der es steht
    own: Option<(Key, Option<File>)>,
}
/// So viele Spiele an einem Rechner sind verschiedene Leute
const WINDOWS: usize = 8;
/// Der Schlüssel in dieser Datei, wenn sie nicht schon ein anderes Fenster benutzt. Fehlt er, entsteht er
fn key(p: &Path) -> Option<(Key, File)> {
    let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(p).ok()?;
    f.try_lock().ok()?;
    let mut t = String::new();
    f.read_to_string(&mut t).ok()?;
    let old = t.lines().find_map(|l| unspell_key(l.trim()));
    if old.is_none() {
        if !t.trim().is_empty() {
            let kept = skald_files::keep_copy(p, t.as_bytes()).ok()?;
            let (p, kept) = (p.display(), kept.display());
            log::warn!("{p} is damaged and kept as {kept}: servers will not recognise this player any more");
        }
        let new: Key = random();
        let text = format!("{}\n{ABOUT}\n", spell(&new));
        f.set_len(0).and_then(|_| f.rewind()).and_then(|_| f.write_all(text.as_bytes())).ok()?;
        f.sync_all().ok()?;
        return Some((new, f));
    }
    Some((old?, f))
}
const ABOUT: &str =
    "-- This is how servers recognise you. Show it to nobody, and copy it to be the same player elsewhere.";
fn spelled((key, secret): &Place) -> String {
    format!("{} {}\n", spell(key), spell(secret))
}
fn read(p: &Path) -> Option<Place> {
    let mut f = OpenOptions::new().read(true).write(true).open(p).ok()?;
    f.try_lock().ok()?;
    let old = f.metadata().and_then(|m| m.modified()).ok()?.elapsed().is_ok_and(|t| t > OLD);
    let mut t = String::new();
    f.read_to_string(&mut t).ok()?;
    let place = t.trim().split_once(' ').and_then(|(k, s)| Some((unspell_key(k)?, unspell(s)?.try_into().ok()?)));
    if old || place.is_none() {
        drop(f);
        let _ = fs::remove_file(p);
        return None;
    }
    place
}
impl Memory {
    pub fn new(saves: Arc<Saves>) -> Self {
        Self { saves, held: None, own: None }
    }
    pub fn dir(&self) -> Option<PathBuf> {
        self.saves.dir()
    }
    /// Der eigene Schlüssel. Er bleibt auf diesem Rechner: Ein Server bekommt nur zu sehen, was daraus für ihn wird
    pub fn own(&mut self) -> Key {
        if let Some((k, _)) = &self.own {
            return *k;
        }
        let dir = self.saves.dir().filter(|d| fs::create_dir_all(d).is_ok());
        let name = |n: usize| -> String { if n == 1 { "player.key".into() } else { format!("player{n}.key") } };
        let kept = dir.as_ref().and_then(|d| (1..=WINDOWS).find_map(|n| key(&d.join(name(n)))));
        if kept.is_none() && dir.is_some() {
            log::warn!("net: player.key cannot be read or written, servers will not recognise this player next time");
        }
        let (k, f) = kept.map_or_else(|| (random(), None), |(k, f)| (k, Some(f)));
        self.own = Some((k, f));
        k
    }
    fn left(&self) -> Vec<(PathBuf, Place)> {
        let all = self.saves.dir().and_then(|d| fs::read_dir(d).ok());
        let all = all.into_iter().flatten().flatten().map(|e| e.path());
        all.filter(|p| p.extension().is_some_and(|x| x == "seat"))
            .filter_map(|p| Some((p.clone(), read(&p)?)))
            .collect()
    }
    pub fn all(&self) -> Vec<Place> {
        self.left().into_iter().map(|l| l.1).collect()
    }
    /// Hier sitzt dieses Programm jetzt, `None`: Es ist mit Absicht nirgends mehr
    pub fn hold(&mut self, place: Option<Place>) {
        if self.held.as_ref().map(|h| h.0) == place {
            return;
        }
        if let Some((_, p, f)) = self.held.take() {
            drop(f);
            let _ = fs::remove_file(p);
        }
        let (Some(place), Some(dir)) = (place, self.saves.dir()) else { return };
        // Derselbe Platz, noch von vor dem Absturz
        self.left().into_iter().filter(|l| l.1 == place).for_each(|l| drop(fs::remove_file(l.0)));
        let path = dir.join(format!("{}.seat", spell(&random::<8>())));
        let file = fs::create_dir_all(&dir).and_then(|_| {
            let mut f = File::create_new(&path)?;
            f.try_lock()?;
            f.write_all(spelled(&place).as_bytes())?;
            Ok(f)
        });
        match file {
            Ok(f) => self.held = Some((place, path, f)),
            Err(e) => log::warn!("net: the seat cannot be remembered for the case of a crash: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_player_keeps_the_key_and_a_second_window_is_somebody_else() {
        let dir = std::env::temp_dir().join(format!("skald_own_{}", std::process::id()));
        let saves = Arc::new(Saves::default());
        saves.open(&dir);
        let (mut a, mut b) = (Memory::new(saves.clone()), Memory::new(saves.clone()));
        let (first, second) = (a.own(), b.own());
        assert!(first == a.own() && first != second);
        drop((a, b));
        assert_eq!(Memory::new(saves.clone()).own(), first);
        std::fs::write(dir.join("player.key"), "damaged").unwrap();
        assert_ne!(Memory::new(saves).own(), first);
        assert_eq!(std::fs::read_to_string(dir.join("player.kept")).unwrap(), "damaged");
        assert_ne!(Memory::new(Default::default()).own(), first);
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn only_what_nobody_holds_can_be_taken_again() {
        let dir = std::env::temp_dir().join(format!("skald_seats_{}", std::process::id()));
        let saves = Arc::new(Saves::default());
        saves.open(&dir);
        let (mut a, mut b) = (Memory::new(saves.clone()), Memory::new(saves));
        a.hold(Some(([1; 32], [2; 16])));
        b.hold(Some(([1; 32], [3; 16])));
        assert!(a.all().is_empty() && b.all().is_empty());
        // Abgestürzt: Die Datei bleibt, niemand hält sie mehr
        drop(a);
        assert_eq!(b.all(), [([1; 32], [2; 16])]);
        b.hold(Some(([1; 32], [2; 16])));
        assert!(b.all().is_empty());
        b.hold(None);
        assert!(std::fs::read_dir(&dir).unwrap().next().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
