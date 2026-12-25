//! Fertig Geschriebenes an die Stelle der alten Datei setzen: Spielstände und Einstellungen.
use std::{
    fs::File,
    io::{ErrorKind, Result, Write},
    path::{Path, PathBuf},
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
pub fn save(p: &Path, b: &[u8]) -> Result<()> {
    p.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    let tmp = beside(p);
    let write = || {
        let mut f = File::create(&tmp)?;
        f.write_all(b)?;
        f.sync_all()?;
        drop(f);
        replace(&tmp, p)
    };
    write().inspect_err(|_| drop(std::fs::remove_file(&tmp)))
}
fn beside(p: &Path) -> PathBuf {
    let mut name = p.as_os_str().to_owned();
    name.push(".tmp");
    name.into()
}
pub fn keep_copy(p: &Path, old: &[u8]) -> Result<PathBuf> {
    for n in 1..100 {
        let to = p.with_extension(if n == 1 { "kept".into() } else { format!("kept{n}") });
        match std::fs::read(&to) {
            Ok(b) if b == old => return Ok(to),
            Err(e) if e.kind() == ErrorKind::NotFound => return save(&to, old).map(|()| to),
            _ => {}
        }
    }
    Err(ErrorKind::AlreadyExists.into())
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
    #[test]
    fn every_old_file_is_kept_once() {
        let d = std::env::temp_dir().join(format!("skald-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (p, other) = (d.join("a.save"), d.join("a.tmp"));
        save(&other, b"new").unwrap();
        let kept = [b"1", b"2", b"1"].map(|b| keep_copy(&p, b).unwrap());
        assert_eq!(kept, ["a.kept", "a.kept2", "a.kept"].map(|n| d.join(n)));
        assert_eq!(std::fs::read(&kept[1]).unwrap(), b"2");
        assert_eq!(std::fs::read(&other).unwrap(), b"new");
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_file_is_saved_whole_or_the_old_one_stays() {
        let d = std::env::temp_dir().join(format!("skald-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let p = d.join("deeper/a.json");
        save(&p, b"1").unwrap();
        save(&p, b"22").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"22");
        assert_eq!(std::fs::read_dir(d.join("deeper")).unwrap().count(), 1);
        std::fs::create_dir(beside(&p)).unwrap();
        assert!(save(&p, b"333").is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"22");
        std::fs::remove_dir_all(d).unwrap();
    }
}
