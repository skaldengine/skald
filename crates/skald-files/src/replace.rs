//! Fertig Geschriebenes an die Stelle der alten Datei setzen: Spielstände und Einstellungen.
use std::{
    io::{ErrorKind, Result},
    path::Path,
    time::Duration,
};

/// Umbenennen, auch über eine vorhandene Datei. Unter Windows hält ein Virenscanner fest, was eben geschrieben wurde,
/// oft nur für einen Augenblick: Dann noch einmal, zusammen höchstens eine knappe Drittelsekunde lang
pub fn replace(from: &Path, to: &Path) -> Result<()> {
    for wait in [5, 20, 60, 200] {
        match std::fs::rename(from, to) {
            Err(e) if e.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(wait)),
            r => return r,
        }
    }
    std::fs::rename(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_new_file_takes_the_place_of_the_old() {
        let d = std::env::temp_dir().join(format!("skald-replace-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (new, old) = (d.join("a.tmp"), d.join("a.save"));
        std::fs::write(&new, "2").unwrap();
        std::fs::write(&old, "1").unwrap();
        replace(&new, &old).unwrap();
        assert!(std::fs::read_to_string(&old).unwrap() == "2" && !new.exists());
        assert_eq!(replace(&new, &old).unwrap_err().kind(), ErrorKind::NotFound);
        std::fs::remove_dir_all(d).unwrap();
    }
}
