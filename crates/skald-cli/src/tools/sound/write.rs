//! Klänge als Dateien: alle Fassungen, und was von früheren übrig ist, kommt weg.
use super::{New, rules};
use anyhow::{Result, ensure};
use rayon::prelude::*;
use serde_json::{Value, json};
use skald_sound::clip::KINDS;
use skald_tones::{Clip, Kind, level};
use std::path::{Path, PathBuf};

/// Dateien in `sounds/`, die zu diesem Klang gehören, auch als Fassung
fn files(dir: &Path, name: &str) -> Vec<PathBuf> {
    let fits = |p: &PathBuf| {
        let kind = p.extension().is_some_and(|x| KINDS.iter().any(|k| x == *k));
        let stem = p.file_stem().unwrap_or_default().to_string_lossy();
        let nr = |s: &str| s.strip_prefix('_').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        kind && stem.strip_prefix(name).is_some_and(|rest| rest.is_empty() || nr(rest))
    };
    let all = std::fs::read_dir(dir.join("sounds")).into_iter().flatten().flatten().map(|f| f.path());
    all.filter(fits).collect()
}
/// Der Name ist frei, oder der Klang stammt von diesem Befehl
pub fn free(dir: &Path, name: &str) -> Result<()> {
    let f = rules::file(dir, name);
    ensure!(
        !f.exists() || rules::ours(&f),
        "{} was not written by this command or is yours by now, choose another name",
        f.display()
    );
    let old = files(dir, name);
    ensure!(
        old.is_empty() || f.exists(),
        "The game already has a sound '{name}' ({}), choose another name or delete it",
        old[0].display()
    );
    Ok(())
}
/// Bis zu dieser Länge liegt ein Klang ausgepackt im Speicher, so groß darf auch die Datei sein
const SHORT: f32 = 6.0;
/// Schreibt einen Klang und nennt seine Datei
pub fn save(dir: &Path, name: &str, c: &Clip, wav: bool) -> Result<PathBuf> {
    let (end, bytes) = if wav || c.secs() <= SHORT { ("wav", c.wav()) } else { ("opus", c.opus()?) };
    let f = dir.join("sounds").join(format!("{name}.{end}"));
    std::fs::create_dir_all(dir.join("sounds"))?;
    std::fs::write(&f, bytes)?;
    Ok(f)
}
/// Löscht, was von `old` nicht noch einmal geschrieben wurde
pub fn clear(old: Vec<PathBuf>, new: &[PathBuf]) -> Result<()> {
    for f in old.iter().filter(|f| !new.contains(f)) {
        std::fs::remove_file(f)?;
    }
    Ok(())
}
pub fn sound(dir: &Path, name: &str, k: &Kind, n: &New) -> Result<Value> {
    let (want, versions) = (n.want(), n.versions.unwrap_or(k.versions));
    let names = skald_tones::files(name, versions);
    let clips = (0..versions).into_par_iter().map(|i| k.make(&want, i)).collect::<Result<Vec<_>>>()?;
    // Erst die Regeln: Bricht danach etwas ab, erkennt der Befehl seine Dateien trotzdem wieder
    let rules = rules::write(dir, name, k, versions, &n.again(name, k.name))?;
    let old = files(dir, name);
    let new = names.iter().zip(&clips).map(|(f, c)| save(dir, f, c, n.wav)).collect::<Result<Vec<_>>>()?;
    clear(old, &new)?;
    let tenth = |x: f32| (x as f64 * 10.0).round() / 10.0;
    let c = &clips[0];
    let next = match (k.pair, k.looped, k.wide) {
        (Some(p), ..) => {
            let what = p.split_once('/').map_or(p, |p| p.0);
            format!("audio:hit(\"{what}\", e.pos, 0.6) in a script plays it on that ground")
        }
        (_, true, true) => format!("[[sound.ambience]] with sound = \"{name}\" plays it everywhere in a scene"),
        (_, true, false) => {
            format!("[[sound.emitter]] with sound = \"{name}\" and pos = [0, 1, 0] puts it into a scene")
        }
        _ if k.bus.is_some() => format!("audio:play(\"{name}\") in a script plays it"),
        _ => format!("audio:play(\"{name}\", {{ pos = e.pos }}) in a script plays it"),
    };
    Ok(json!({
        "sound": name, "like": k.name, "about": k.about, "files": new, "rules": rules,
        "seconds": (c.secs() as f64 * 100.0).round() / 100.0, "loop": k.looped,
        "loudness": tenth(level::loudness(&c.sides, c.looped)), "peak": tenth(level::peak_db(&c.sides)),
        "next": next,
    }))
}
