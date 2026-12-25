use std::{
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
};

pub fn check_name(name: &str) -> Result<()> {
    let climbs = |part: &str| part.matches('.').count() > 1 && part.chars().all(|c| c == '.' || c == ' ');
    if name.starts_with('/') || name.contains(['\\', ':', '\0']) || name.split('/').any(climbs) {
        return Err(refused(format!(
            "'{name}' does not name a file of the game: write its path from the folder of the game, with / between \
             the folders and without '..' or a drive"
        )));
    }
    Ok(())
}
pub fn within(dir: &Path, name: &str) -> Result<PathBuf> {
    check_name(name)?;
    let path = dir.join(name);
    if stays(dir, &path) {
        return Ok(path);
    }
    let dir = dir.display();
    Err(refused(format!("'{name}' is reached through a link that leads out of {dir}, copy the file into that folder")))
}
pub fn place(dir: &Path, name: &str) -> PathBuf {
    if check_name(name).is_ok() {
        return dir.join(name);
    }
    dir.join("refused").join(name.replace(['/', '\\', ':', '.', '\0'], "_"))
}
pub fn stays(dir: &Path, path: &Path) -> bool {
    if crate::inside(path).is_some() {
        return true;
    }
    let Ok(rest) = path.strip_prefix(dir) else { return false };
    let mut at = dir.to_path_buf();
    for part in rest.components() {
        at.push(part);
        match std::fs::symlink_metadata(&at) {
            Ok(m) if m.is_symlink() => return real(path).or_else(|| real(&at)).zip(real(dir)).is_some_and(ends_inside),
            Ok(_) => {}
            Err(_) => return true,
        }
    }
    true
}
fn ends_inside((path, dir): (PathBuf, PathBuf)) -> bool {
    path.starts_with(dir)
}
fn real(path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok()
}
fn refused(why: String) -> Error {
    Error::new(ErrorKind::InvalidInput, why)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("skald-names-{name}-{}", std::process::id()));
        fs::remove_dir_all(&d).ok();
        fs::create_dir_all(d.join("game").join("scripts")).unwrap();
        fs::create_dir_all(d.join("other")).unwrap();
        fs::write(d.join("other").join("notes.toml"), "a = 1").unwrap();
        d
    }
    #[cfg(unix)]
    fn link(to: &Path, at: &Path) {
        std::os::unix::fs::symlink(to, at).unwrap();
    }
    #[cfg(windows)]
    fn link(to: &Path, at: &Path) {
        let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    }

    #[test]
    fn a_name_stays_in_its_folder() {
        for good in ["", "a.toml", "maps/cave/a b.tmj", "scenes/v1.2..old.toml", "./a", "model#3", "über/ß.png", "a//b"]
        {
            assert!(check_name(good).is_ok(), "{good}");
        }
        for bad in [
            "../a",
            "a/../../b",
            "a/..",
            "..",
            ".. /a",
            ". ./a",
            ".../a",
            "/etc/a",
            "//host/share/a",
            "\\\\host\\share\\a",
            "..\\a",
            "a\\b",
            "\\a",
            "C:/a",
            "C:a",
            "c:\\a",
            "a/C:/b",
            "a.toml:other",
            "a\0b",
        ] {
            let e = check_name(bad).unwrap_err();
            assert!(e.to_string().contains("does not name a file of the game"), "{bad}: {e}");
            assert!(place(Path::new("cache"), bad).starts_with(Path::new("cache").join("refused")), "{bad}");
            assert_eq!(place(Path::new("cache"), bad).components().count(), 3, "{bad}");
        }
        assert_eq!(place(Path::new("cache"), "a/b"), Path::new("cache").join("a/b"));
    }
    #[test]
    fn a_plain_join_leaves_the_folder_and_within_does_not() {
        let d = folder("leave");
        let (game, other) = (d.join("game"), d.join("other").join("notes.toml"));
        let whole = other.to_string_lossy().into_owned();
        for name in ["../other/notes.toml", whole.as_str()] {
            assert_eq!(fs::read_to_string(game.join(name)).unwrap(), "a = 1", "{name}");
            assert!(within(&game, name).is_err(), "{name}");
        }
        assert_eq!(within(&game, "scripts/new.luau").unwrap(), game.join("scripts/new.luau"));
        fs::remove_dir_all(d).ok();
    }
    #[test]
    fn a_link_may_not_lead_out() {
        let d = folder("links");
        let game = d.join("game");
        fs::write(game.join("scripts").join("a.toml"), "").unwrap();
        link(&d.join("other"), &game.join("out"));
        link(&game.join("scripts"), &game.join("again"));
        assert!(within(&game, "out/notes.toml").unwrap_err().to_string().contains("a link that leads out of"));
        assert!(within(&game, "out").is_err() && within(&game, "out/missing.toml").is_err());
        assert!(within(&game, "again/a.toml").is_ok() && within(&game, "scripts/a.toml").is_ok());
        link(&game, &d.join("shared"));
        assert!(within(&d.join("shared"), "scripts/a.toml").is_ok());
        fs::remove_dir_all(d).ok();
    }
}
