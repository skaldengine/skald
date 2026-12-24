//! Fertig gerechnete Länder im Ordner für Aufbereitetes. Im fertigen Spiel liegen sie im Paket.
use crate::{assets::Cooker, files};
use skald_land::Keep;
use std::{fs, path::PathBuf, time::SystemTime};

/// Beim Bauen an einem Land entsteht mit jeder Änderung ein neuer Stand. Gelesen oder geschrieben bleiben die letzten so
/// vielen, und so viele mehr für jedes Land des Spiels: Raster, und die kleinen Dateien der Straßen, die sich ihren Weg
/// suchen
const MOST: [(&str, usize, usize); 2] = [("land", 10, 2), ("way", 200, 60)];

/// Die beiden Ordner, und wie viele Länder das Spiel hat
pub(super) struct Shelf([PathBuf; 2], usize);
impl Shelf {
    pub fn new(c: &Cooker, lands: usize) -> Self {
        Self(c.land_dirs(), lands)
    }
    fn tidy(&self) {
        MOST.iter().for_each(|(kind, most, each)| self.only(kind, most + each * self.1));
    }
    fn only(&self, kind: &str, most: usize) {
        let Ok(dir) = fs::read_dir(&self.0[0]) else { return };
        let mut all: Vec<(SystemTime, PathBuf)> = dir
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == kind))
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
            .collect();
        all.sort();
        let old = all.len().saturating_sub(most);
        all[..old].iter().for_each(|f| drop(fs::remove_file(&f.1)));
    }
}
impl Keep for Shelf {
    fn get(&self, name: &str) -> Option<Vec<u8>> {
        let own = self.0[0].join(name);
        if let Ok(b) = files::read(&own) {
            // Was noch jemand braucht, gilt als neu und geht beim Aufräumen zuletzt
            let _ = fs::File::options().write(true).open(&own).and_then(|f| f.set_modified(SystemTime::now()));
            return Some(b);
        }
        files::read(self.0[1].join(name)).ok()
    }
    fn put(&self, name: &str, data: &[u8]) {
        // Erst daneben schreiben, dann umbenennen: Einen halben Stand liest niemand
        let done = self.0[0].join(name);
        let part = done.with_extension(format!("part{}", std::process::id()));
        let _ = fs::create_dir_all(&self.0[0]);
        if let Err(e) = fs::write(&part, data).and_then(|_| fs::rename(&part, &done)) {
            let _ = fs::remove_file(&part);
            let dir = self.0[0].display();
            log::warn!("{name} of a landscape could not be stored in {dir}, so every start computes it again: {e}");
        }
        self.tidy();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn what_is_still_read_stays_when_older_things_go() {
        let d = std::env::temp_dir().join(format!("skald_shelf_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let s = Shelf([d.join("a"), d.join("b")], 1);
        let put = |n: usize, age: u64| {
            s.put(&format!("{n}.land"), &[n as u8]);
            let f = fs::File::options().write(true).open(d.join(format!("a/{n}.land"))).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
        };
        (0..12).for_each(|n| put(n, 1000 - n as u64));
        assert_eq!(s.get("0.land"), Some(vec![0]));
        put(12, 0);
        assert!(s.get("0.land").is_some() && s.get("1.land").is_none() && s.get("2.land").is_some());
        let _ = fs::remove_dir_all(&d);
    }
}
