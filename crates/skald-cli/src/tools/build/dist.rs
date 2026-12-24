//! Der Ordner des fertigen Spiels: alten Stand entfernen, neuen vorstellen.
use super::kinds;
use anyhow::{Context, Result, ensure};
use skald_core::files::{MANIFEST, Manifest, is_pack, list, own_pack, walk};
use std::{
    path::{Component, Path, PathBuf},
    time::Instant,
};

/// Alten Stand löschen, aber nie eine fremde Datei. Einen Ordner, der kein Bau ist, rührt er nicht an.
pub fn clear(dist: &Path, program: &str) -> Result<()> {
    if !dist.exists() {
        return Ok(());
    }
    let Some(old) = ours(dist, program)? else {
        ensure!(
            std::fs::read_dir(dist)?.next().is_none(),
            "{} contains other files, nothing was deleted. Choose another folder with --out",
            dist.display()
        );
        return Ok(());
    };
    for f in old.iter().filter(|f| f.exists()) {
        std::fs::remove_file(f).with_context(|| format!("could not delete {}. Is the game running?", f.display()))?;
        // Leere Ordner gehen mit, volle bleiben stehen
        for d in f.ancestors().skip(1).take_while(|d| *d != dist) {
            if std::fs::remove_dir(d).is_err() {
                break;
            }
        }
    }
    Ok(())
}
/// Was ein früherer Bau hier hingelegt hat, `None` für einen fremden Ordner
fn ours(dist: &Path, program: &str) -> Result<Option<Vec<PathBuf>>> {
    let (exe, mut v) = (dist.join(program), list(dist));
    if let Some(m) = Manifest::read(dist)? {
        // Von einem abgebrochenen Bau bleibt auch eine halbe Paketdatei liegen
        v.retain(|p| is_pack(p) || m.building && p.extension().is_some_and(|x| x == "skp"));
        if m.building || m.files.is_empty() {
            // Abgebrochen oder aus der Zeit, als die Liste noch fehlte
            v.push(exe);
            ["games", "shaders", "cache"].iter().for_each(|d| v.extend(walk(dist.join(d))));
        }
        for f in m.files {
            let p = Path::new(&f);
            ensure!(p.components().all(|c| matches!(c, Component::Normal(_))), "{MANIFEST} names a strange file: {f}");
            v.push(dist.join(p));
        }
        // Zuletzt, damit ein halb gelöschter Ordner noch als eigener zu erkennen ist
        v.push(dist.join(MANIFEST));
        return Ok(Some(v));
    }
    // Ein Flicken oder ein einzelnes Programm: nichts anderes darf hier liegen
    let single = exe.is_file() && own_pack(&exe)?.is_some();
    let own = (single || v.iter().any(|p| is_pack(p))) && v.iter().all(|p| *p == exe || is_pack(p));
    Ok(own.then_some(v))
}

/// Größe des Ordners und seine größten Dateien ausgeben
pub fn report(dist: &Path, t: Instant) {
    let mut v: Vec<_> = walk(dist).into_iter().map(|p| (std::fs::metadata(&p).map_or(0, |m| m.len()), p)).collect();
    v.sort();
    let sum: u64 = v.iter().map(|x| x.0).sum();
    println!(
        "Done in {:.0} s: {} ({:.2} GB, {} files)",
        t.elapsed().as_secs_f32(),
        dist.display(),
        sum as f64 / 1e9,
        v.len()
    );
    for (b, p) in v.iter().rev().take(6) {
        println!("  {:6} MB  {}", b / 1_000_000, p.strip_prefix(dist).unwrap_or(p).display());
    }
    let all = kinds::inside(v.iter().map(|x| x.1.as_path()).filter(|p| is_pack(p)));
    if !all.is_empty() {
        let one = |k: &kinds::Kind| format!("{} {:.1} MB", k.name, k.stored as f64 / 1e6);
        println!("Inside: {}", all.iter().map(one).collect::<Vec<_>>().join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::files::Writer;

    fn folder(n: &str, files: &[&str]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("skald_dist_{n}"));
        std::fs::remove_dir_all(&d).ok();
        for f in files {
            std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            std::fs::write(d.join(f), "x").unwrap();
        }
        d
    }
    fn left(d: &Path) -> Vec<String> {
        walk(d).iter().map(|p| p.strip_prefix(d).unwrap().to_string_lossy().replace('\\', "/")).collect()
    }
    fn pack(d: &Path, n: &str) {
        let mut w = Writer::new(d, n, None);
        w.add("a", b"a").unwrap();
        w.finish().unwrap();
    }
    #[test]
    fn deletes_only_its_own() {
        let d = folder("own", &["S.exe", "shaders/a.slang", "shaders/meins.txt", "notiz.txt", "fremd.skp"]);
        pack(&d, "base");
        pack(&d, "patch1");
        let files = ["S.exe", "shaders/a.slang"].map(String::from).into();
        Manifest { files, ..Default::default() }.write(&d).unwrap();
        clear(&d, "S.exe").unwrap();
        assert_eq!(left(&d), ["fremd.skp", "notiz.txt", "shaders/meins.txt"]);
        assert!(clear(&d, "S.exe").unwrap_err().to_string().contains("contains other files"));
        assert_eq!(left(&d).len(), 3);
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn old_and_broken_builds() {
        let d = folder("old", &["S.exe", "games/x/game.toml", "cache/cooked/a.skm", "bild.png"]);
        std::fs::write(d.join(MANIFEST), r#"{"game":"x"}"#).unwrap();
        clear(&d, "S.exe").unwrap();
        assert_eq!(left(&d), ["bild.png"]);
        assert!(!d.join("games").exists() && !d.join("cache").exists());
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn an_interrupted_build_is_in_nobodys_way() {
        let d = folder("half", &["S.exe", "base.skp", "bild.png"]);
        Manifest { building: true, files: vec!["S.exe".into()], ..Default::default() }.write(&d).unwrap();
        clear(&d, "S.exe").unwrap();
        assert_eq!(left(&d), ["bild.png"]);
        std::fs::remove_file(d.join("bild.png")).unwrap();
        // Ein Flicken hat kein skald.pack, er muss sich selbst zu erkennen geben
        let mut w = Writer::new(&d, "patch1", None);
        w.add("a", b"a").unwrap();
        drop(w);
        assert!(is_pack(&d.join("patch1.skp")));
        clear(&d, "S.exe").unwrap();
        assert!(left(&d).is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn patch_folders() {
        let d = folder("patch", &["S.exe"]);
        assert!(clear(&d, "S.exe").is_err());
        pack(&d, "patch1");
        clear(&d, "S.exe").unwrap();
        assert!(left(&d).is_empty());
        clear(&d, "S.exe").unwrap();
        std::fs::remove_dir_all(d).unwrap();
    }
}
