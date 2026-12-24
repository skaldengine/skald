//! `sound/<name>.toml`: Lautstärke, Größe und wozu ein Klang gehört. Geschrieben wird nur, was das Spiel noch nicht hat.
use anyhow::{Context, Result};
use skald_core::audio::book::Book;
use skald_tones::Kind;
use std::path::{Path, PathBuf};

/// Daran erkennt der Befehl seine Klänge wieder
const OURS: &str = "# Made by 'skald sound new'";

pub fn file(dir: &Path, name: &str) -> PathBuf {
    dir.join("sound").join(format!("{name}.toml"))
}
/// Hat dieser Befehl die Klänge geschrieben, die die Datei beschreibt?
pub fn ours(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|t| t.starts_with(OURS))
}
/// Zwei Zeilen am Anfang
pub fn head(again: &str) -> String {
    format!(
        "{OURS}, which replaces the files in sounds/ when you repeat it. Delete these lines to stop that.\n# {again}\n"
    )
}
/// Schreibt die Regeln oder erneuert darin nur den Befehl: Was jemand daran geändert hat, bleibt
pub fn write(dir: &Path, name: &str, k: &Kind, versions: usize, again: &str) -> Result<PathBuf> {
    let f = file(dir, name);
    let text = match std::fs::read_to_string(&f) {
        Ok(t) => head(again) + &t.lines().skip(2).map(|l| format!("{l}\n")).collect::<String>(),
        Err(_) => {
            let book = Book::read(dir).context("The rules for sounds cannot be read, fix them first")?;
            head(again) + &table(&book, name, k, versions)
        }
    };
    skald_edit::write(&f, &text)?;
    Ok(f)
}
fn table(b: &Book, name: &str, k: &Kind, versions: usize) -> String {
    let mut t = String::new();
    if !b.sound.contains_key(name) {
        t += &format!("[sound.{name}]\nvolume = {}\n", k.volume);
        if k.size > 0.0 {
            t += &format!("size = {}\n", k.size);
        }
        if let Some(bus) = k.bus {
            t += &format!("bus = \"{bus}\"\n");
        }
        // Eine Oberfläche klingt immer gleich, alles andere nie ganz
        if !k.looped && k.bus.is_none() {
            let vary = if versions > 1 { 1.5 } else { 1.0 };
            t += &format!("vary = {vary}\nvary_pitch = 0.04\n");
        }
    }
    let Some(pair) = k.pair.filter(|p| !b.pair.contains_key(*p)) else { return t };
    t += &format!("[[pair.\"{pair}\"]]\nsound = \"{name}\"\n");
    let ground = pair.split_once('/').map_or("", |p| p.1);
    if b.surfaces.index(ground).is_none() {
        t += &format!("[surface.{ground}]\nnames = [\"{ground}*\"]\n");
    }
    t
}
