//! `skald pack`: in Paketdateien hineinsehen und ein fertiges Spiel prüfen, bevor es zu den Spielern geht.
use super::build::kinds;
use crate::client::pretty;
use anyhow::{Context, Result, bail, ensure};
use memchr::memmem::find;
use rayon::prelude::*;
use serde_json::{Value, json};
use skald_core::files::{Manifest, Pack, Packs, hash, is_pack, own_pack, walk};
use std::path::{Path, PathBuf};

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// List what a pack file holds, with sizes
    List {
        /// A .skp file, or the program of a game built with --split single
        file: PathBuf,
    },
    /// Read a finished game completely: checksums, missing files, and paths of your own computer that slipped in
    Check {
        /// Folder of the game, such as dist/<title>
        folder: PathBuf,
    },
}
pub fn run(c: &Cmd) -> Result<()> {
    let v = match c {
        Cmd::List { file } => list(file)?,
        Cmd::Check { folder } => check(folder)?,
    };
    println!("{}", pretty(&v));
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}
fn list(f: &Path) -> Result<Value> {
    let own = own_pack(f)?;
    ensure!(own.is_some() || is_pack(f), "{} is not a Skald pack file", f.display());
    let base = own.map_or(0, |x| x.0);
    let (p, entries) = Pack::open_at(f, base)?;
    let files: Vec<_> = entries
        .iter()
        .map(|e| match e {
            e if e.gone => json!({"path": e.path, "removed": true}),
            // Der Anfang oder das Ende steht in einer anderen Datei
            e if e.blocks.len() as u64 != e.size.div_ceil(p.block as u64) => {
                json!({"path": e.path, "size": e.size, "stored": e.stored(), "from": e.at, "partial": true})
            }
            e => json!({"path": e.path, "size": e.size, "stored": e.stored()}),
        })
        .collect();
    let sum = |f: fn(&skald_core::files::Entry) -> u64| entries.iter().map(f).sum::<u64>();
    Ok(json!({
        "file": f.display().to_string(),
        "id": format!("{:016x}", p.id),
        "count": files.len(),
        "size": sum(|e| e.size),
        "stored": sum(|e| e.stored()),
        "kinds": kinds::sum(&entries),
        "files": files,
    }))
}

fn check(dir: &Path) -> Result<Value> {
    let secret = secrets();
    let (packs, m) = match Manifest::read(dir)? {
        Some(m) if m.building => {
            bail!("The game in {} is incomplete, its build was interrupted. Run 'skald build' again.", dir.display())
        }
        Some(m) => (Packs::of(dir, &m)?, m),
        None => single(dir)?,
    };
    let mut err: Vec<String> =
        m.files.iter().filter(|f| !dir.join(f).is_file()).map(|f| format!("{f} is missing")).collect();
    // Lose liegt mindestens das Programm, bei manchen Spielen alles
    let mut disk = walk(dir);
    disk.retain(|p| p.extension().is_none_or(|x| x != "skp"));
    let loose = |p: &PathBuf| {
        let n = p.strip_prefix(dir).unwrap_or(p).to_string_lossy();
        std::fs::read(p).map_err(|e| format!("{n} cannot be read: {e}")).and_then(|b| leak(&n, &b, &secret))
    };
    err.par_extend(disk.par_iter().filter_map(|p| loose(p).err()));
    let lose: u64 = disk.iter().map(|p| std::fs::metadata(p).map_or(0, |m| m.len())).sum();
    let inside: Vec<_> = packs.iter().flat_map(|p| p.iter()).collect();
    for c in inside.chunks(rayon::current_num_threads()) {
        err.par_extend(c.par_iter().filter_map(|(n, f)| {
            let b = match packs.as_ref()?.read(n) {
                Ok(b) => b,
                Err(e) => return Some(format!("{n}: {e}")),
            };
            if hash(&b) != f.hash { Some(format!("{n} has the wrong content")) } else { leak(n, &b, &secret).err() }
        }));
    }
    err.sort();
    Ok(json!({
        "game": m.game,
        "packs": packs.iter().flat_map(|p| p.packs()).map(|p| p.path.file_name()?.to_str()).collect::<Vec<_>>(),
        "files": inside.len() + disk.len(),
        "size": lose + inside.iter().map(|f| f.1.size).sum::<u64>(),
        "stored": lose + inside.iter().map(|f| f.1.stored()).sum::<u64>(),
        "errors": err,
    }))
}
/// Ein Spiel, das ganz in seinem Programm steckt
fn single(dir: &Path) -> Result<(Option<Packs>, Manifest)> {
    for p in std::fs::read_dir(dir).with_context(|| format!("{} is missing", dir.display()))?.flatten() {
        if p.path().is_file()
            && let Some((k, m)) = Packs::single(&p.path())?
        {
            return Ok((Some(k), m));
        }
    }
    bail!("{} holds no finished game. 'skald build' creates one.", dir.display())
}

/// Woran man den Ordner des Benutzers in einer Datei erkennt, in allen üblichen Schreibweisen
fn secrets() -> Vec<String> {
    let home = std::env::home_dir().filter(|h| h.components().count() > 1).unwrap_or_default();
    // Ohne Laufwerk: `/c/Users/…` und `C:\Users\…` enden gleich
    let h = home.to_string_lossy().replace('\\', "/");
    let h = h.split_once(':').map_or(h.as_str(), |x| x.1);
    if h.len() < 4 { vec![] } else { ["/", "\\", "\\\\"].map(|s| h.replace('/', s)).into() }
}
/// Fehler, wenn der Ordner des Benutzers darin steht. Sieht auch in Dateien, die selbst gepackt sind.
fn leak(name: &str, b: &[u8], secret: &[String]) -> Result<(), String> {
    let open = b.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]).then(|| zstd::decode_all(b)).transpose();
    let open = open.map_err(|e| format!("{name} is damaged: {e}"))?;
    let b = open.as_deref().unwrap_or(b);
    match secret.iter().find(|s| find(b, s.as_bytes()).is_some()) {
        Some(s) => Err(format!("{name} contains the path of your user folder ({s})")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_own_paths() {
        let s = ["/Users/ich".to_string(), "\\Users\\ich".to_string()];
        assert!(leak("a", b"-- C:\\Users\\ich\\x", &s).unwrap_err().starts_with("a contains the path"));
        let z = zstd::encode_all(&b"source=/c/Users/ich/bild.png"[..], 3).unwrap();
        assert!(leak("a", &z, &s).is_err() && leak("a", b"Users", &s).is_ok());
        assert!(leak("a", &z[..z.len() - 3], &s).unwrap_err().contains("damaged"));
    }
}
