//! `skald new`: kleine, sofort spielbare Spiele, eines je Art. Alle Modelle, Oberflächen und Klänge entstehen hier aus
//! Rechenregeln, danach liegen sie als ganz normale Dateien im Spiel und dürfen ersetzt werden.
//!
//! Eine Art ist ein Ordner: `games/<art>/` mit den Texten und einer `kind.toml`, die Modelle und Klänge nennt.
pub mod art;
mod kinds;
pub mod models;
mod names;
mod place;
pub mod progress;
pub mod shaders;
mod skin;
pub mod sounds;
mod terrain;
pub mod textures;

use anyhow::{Context, Result, ensure};
pub use kinds::{KINDS, Kind};
pub use names::{name_ok, slug};
pub use place::NewGame;
use std::{
    hash::{BuildHasher, Hasher, RandomState},
    path::Path,
};

/// Ohne Angabe
pub const DEFAULT: &str = "thirdperson";
const ENGINE: &str = concat!("engine = \"", env!("CARGO_PKG_VERSION"), "\"\n");

/// Figur und Haltung für ein mitgebrachtes Modell: `characters/…` und `anims/…`
pub const FIGURE: [&str; 2] = [
    include_str!("../games/thirdperson/characters/wanderer.toml"),
    include_str!("../games/thirdperson/anims/wanderer.toml"),
];

pub fn kind(name: &str) -> Result<&'static Kind> {
    let all = || KINDS.iter().map(|k| k.name).collect::<Vec<_>>().join(", ");
    KINDS.iter().find(|k| k.name == name).with_context(|| format!("There is no kind '{name}'. There are: {}", all()))
}
/// Legt den Ordner an, den es noch nicht geben darf
pub fn create(dir: &Path, name: &str, kind: &Kind) -> Result<()> {
    free(dir)?;
    let made = std::fs::create_dir_all(dir).map_err(anyhow::Error::from);
    let r = made.and_then(|()| fill(dir, name, kind)).with_context(|| {
        format!(
            "The game could not be written to {}. Check that you may write there and that the disk has room",
            dir.display()
        )
    });
    if r.is_err() {
        // Halbe Spiele nicht liegen lassen, der Ordner ist von eben
        std::fs::remove_dir_all(dir).ok();
    }
    r
}
/// Unter diesem Namen steht noch nichts
pub(crate) fn free(dir: &Path) -> Result<()> {
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten. Take another name", dir.display());
    Ok(())
}
/// Modelle, Oberflächen, Klänge und Texte schreiben
pub fn fill(dir: &Path, name: &str, kind: &Kind) -> Result<()> {
    let mut title = name.replace(['_', '-'], " ");
    title[..1].make_ascii_uppercase();
    assets(dir, kind)?;
    for (f, t) in kind.files {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap())?;
        match std::str::from_utf8(t) {
            Ok(t) => {
                let text = word(&word(&t.replace("\r\n", "\n"), "TITLE", &title), "NAME", name);
                let info = || format!("{ENGINE}{}", with_id(&text, name));
                std::fs::write(p, if *f == "game.toml" { info() } else { text })?;
            }
            // Bilder bleiben, wie sie sind
            Err(_) => std::fs::write(p, t)?,
        }
    }
    Ok(())
}
fn with_id(text: &str, name: &str) -> String {
    const LETTERS: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
    let n = RandomState::new().build_hasher().finish();
    let tail: String = (0..8).map(|i| LETTERS[(n >> (5 * i)) as usize % 32] as char).collect();
    let id = format!("id = \"{name}-{tail}\"  # folder of the player's saved games, leave it as it is");
    text.replacen('\n', &format!("\n{id}\n"), 1)
}
/// Ersetzt `mark`, wo es allein steht: `NAMES` in einem Skript ist ein eigenes Wort
fn word(text: &str, mark: &str, by: &str) -> String {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(i) = rest.find(mark) {
        let (before, after) = (&rest[..i], &rest[i + mark.len()..]);
        let inside = part(before.chars().last().or(out.chars().last())) || part(after.chars().next());
        out.push_str(before);
        out.push_str(if inside { mark } else { by });
        rest = after;
    }
    out + rest
}
/// Nur was gerechnet wird
pub fn assets(dir: &Path, kind: &Kind) -> Result<()> {
    let (a, b) = rayon::join(
        || textures::write(&dir.join("textures"), &kind.textures),
        || models::write(&dir.join("models"), &kind.models),
    );
    a?;
    b?;
    sounds::write(&dir.join("sounds"), &kind.sounds)?;
    sounds::stock(&dir.join("sounds"), &kind.stock)?;
    art::write(dir, &kind.art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_goes_only_where_it_stands_alone() {
        assert_eq!(word("for NAMES in NAME, my_NAME: NAME", "NAME", "duel"), "for NAMES in duel, my_NAME: duel");
    }
    #[test]
    fn two_games_of_the_same_name_have_ids_of_their_own() {
        let [a, b] = [(); 2].map(|()| with_id("title = \"Duel\"\nstart = \"hall\"\n", "duel"));
        assert!(a != b && a.starts_with("title = \"Duel\"\nid = \"duel-") && a.ends_with("\nstart = \"hall\"\n"));
        for k in KINDS.iter() {
            let t = k.files.iter().find(|x| x.0 == "game.toml").map(|x| String::from_utf8_lossy(x.1)).unwrap();
            let t: toml::Table = with_id(&t.replace("\r\n", "\n"), "duel").parse().unwrap();
            assert!(t["id"].as_str().is_some_and(|i| i.len() == 13), "{}", k.name);
        }
    }
    /// Jede Art nennt nur, was es gibt, und nichts doppelt
    #[test]
    fn kinds_are_complete() {
        for k in KINDS.iter() {
            assert!(k.models.iter().all(|m| models::find(m).is_some()), "{}: models", k.name);
            assert!(k.textures.iter().all(|m| textures::find(m).is_some()), "{}: textures", k.name);
            assert!(k.sounds.iter().all(|m| sounds::find(m).is_some()), "{}: sounds", k.name);
            assert!(k.stock.values().all(|m| skald_tones::find(m).is_some()), "{}: stock", k.name);
            assert!(k.stock.keys().all(|n| !k.sounds.contains(n)), "{}: a sound is made twice", k.name);
            assert!(k.art.iter().all(|m| art::find(m).is_some()), "{}: art", k.name);
            assert!(k.files.iter().any(|x| x.0 == "game.toml"), "{}: game.toml is missing", k.name);
            assert!(k.files.iter().any(|x| x.0.starts_with("bots/")), "{}: no bot", k.name);
        }
        assert!(kind(DEFAULT).is_ok() && kind("chess").is_err());
    }
}
