//! Fertig gerechnete Länder im Ordner für Aufbereitetes. Im fertigen Spiel liegen sie im Paket.
use crate::{assets::Cooker, files};
use skald_land::Keep;
use std::{fs, path::PathBuf, time::SystemTime};

/// Beim Bauen an einem Land entsteht mit jeder Änderung ein neuer Stand. Ältere als so viele gehen: Raster, und die
/// kleinen Dateien der Straßen, die sich ihren Weg suchen
const MOST: [(&str, usize); 2] = [("land", 12), ("way", 60)];

pub(super) struct Shelf([PathBuf; 2]);
impl Shelf {
    pub fn new(c: &Cooker) -> Self {
        Self(c.land_dirs())
    }
    fn tidy(&self) {
        MOST.iter().for_each(|(kind, most)| self.only(kind, *most));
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
        self.0.iter().find_map(|d| files::read(d.join(name)).ok())
    }
    fn put(&self, name: &str, data: &[u8]) {
        // Erst daneben schreiben, dann umbenennen: Einen halben Stand liest niemand
        let done = self.0[0].join(name);
        let part = done.with_extension(format!("part{}", std::process::id()));
        let _ = fs::create_dir_all(&self.0[0]);
        if fs::write(&part, data).and_then(|_| fs::rename(&part, &done)).is_err() {
            let _ = fs::remove_file(&part);
        }
        self.tidy();
    }
}
