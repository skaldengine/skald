pub mod art;
mod copy;
mod kinds;
pub mod models;
mod names;
mod once;
mod place;
pub mod progress;
pub mod shaders;
mod skin;
pub mod sounds;
mod terrain;
pub mod textures;

use anyhow::{Context, Result, bail, ensure};
pub use kinds::{KINDS, Kind};
use names::title;
pub use names::{name_ok, slug};
pub use once::Once;
pub use place::NewGame;
use std::{
    hash::{BuildHasher, Hasher, RandomState},
    path::Path,
};

pub const DEFAULT: &str = "thirdperson";

pub const FIGURE: [&str; 2] = [
    include_str!("../games/thirdperson/characters/wanderer.toml"),
    include_str!("../games/thirdperson/anims/wanderer.toml"),
];

pub const EXAMPLES: [&str; 19] = [
    "arena",
    "cards",
    "factory",
    "firstperson",
    "football",
    "metroidvania",
    "platformer",
    "platformer2d",
    "puzzle",
    "racing",
    "rhythm",
    "rpg2d",
    "story",
    "strategy",
    "survival",
    "tactics",
    "topdown",
    "town",
    "wildlife",
];

pub fn kind(name: &str) -> Result<&'static Kind> {
    if let Some(kind) = KINDS.iter().find(|k| k.name == name) {
        return Ok(kind);
    }
    ensure!(!EXAMPLES.contains(&name), "{}", moved(name));
    let all = KINDS.iter().map(|k| k.name).collect::<Vec<_>>().join(", ");
    bail!("There is no kind '{name}'. There are: {all}. Whole games to begin with: skald new --list")
}
fn moved(name: &str) -> String {
    format!(
        "'{name}' is an example now and is loaded from the internet. Write --example instead of --kind: \
         skald new mygame --example {name}"
    )
}
pub type Assets<'a> = &'a dyn Fn(&Path, &Kind) -> Result<()>;

pub fn create(dir: &Path, name: &str, kind: &Kind) -> Result<()> {
    create_with(dir, name, kind, &assets)
}
pub fn create_with(dir: &Path, name: &str, kind: &Kind, assets: Assets) -> Result<()> {
    within(dir, || fill(dir, name, kind, assets))
}
pub(crate) fn within(dir: &Path, fill: impl FnOnce() -> Result<()>) -> Result<()> {
    free(dir)?;
    let made = std::fs::create_dir_all(dir).map_err(anyhow::Error::from);
    let r = made.and_then(|()| fill()).with_context(|| {
        format!(
            "The game could not be written to {}. Check that you may write there and that the disk has room",
            dir.display()
        )
    });
    if r.is_err() {
        std::fs::remove_dir_all(dir).ok();
    }
    r
}
pub(crate) fn free(dir: &Path) -> Result<()> {
    ensure!(!dir.exists(), "{} already exists, nothing was overwritten. Take another name", dir.display());
    Ok(())
}
fn fill(dir: &Path, name: &str, kind: &Kind, assets: Assets) -> Result<()> {
    let title = title(name);
    assets(dir, kind)?;
    for (f, t) in kind.files {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap())?;
        match std::str::from_utf8(t) {
            Ok(t) => {
                let text = word(&word(&t.replace("\r\n", "\n"), "TITLE", &title), "NAME", name);
                let info = || format!("engine = \"{}\"\n{}", skald_files::RELEASE, with_id(&text, name));
                std::fs::write(p, if *f == "game.toml" { info() } else { text })?;
            }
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
    }
    #[test]
    fn a_kind_that_moved_says_how_to_get_it() {
        let why = |name: &str| kind(name).err().unwrap().to_string();
        assert!(kind(DEFAULT).is_ok());
        assert!(why("chess").contains("There are: ") && why("chess").ends_with("skald new --list"));
        assert!(moved("puzzle").ends_with("skald new mygame --example puzzle"));
        for name in EXAMPLES.iter().filter(|n| KINDS.iter().all(|k| k.name != **n)) {
            assert_eq!(why(name), moved(name));
        }
        let stay = KINDS.iter().map(|k| k.name).filter(|n| !EXAMPLES.contains(n)).collect::<Vec<_>>();
        assert_eq!(stay, ["empty", "thirdperson", "topdown2d"]);
    }
}
