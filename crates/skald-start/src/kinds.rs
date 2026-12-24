//! Die Arten von Spielen. Jede ist ein Ordner in `games/`: seine Dateien sind die Texte des neuen Spiels, seine
//! `kind.toml` sagt, was dazu gerechnet wird. `build.rs` sammelt die Ordner ein, eine Liste gibt es nicht.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

/// Eine Art von Spiel
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    /// So heißt der Ordner
    #[serde(skip)]
    pub name: &'static str,
    /// So heißt sie im Editor
    pub title: String,
    /// Ein Satz für die Hilfe
    pub about: String,
    /// Erste Szene
    #[serde(default = "start")]
    pub scene: String,
    /// `kind.jpg`, 480 × 270. Macht scripts/kind_pictures.py
    #[serde(skip)]
    pub picture: Picture,
    #[serde(skip)]
    pub files: Files,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default)]
    pub textures: Vec<String>,
    #[serde(default)]
    pub sounds: Vec<String>,
    /// Klänge vom Lager (`skald-tones`): Name im Spiel und Art
    #[serde(default)]
    pub stock: BTreeMap<String, String>,
    /// Alles andere, was gerechnet wird: Dateien aus `src/art/`
    #[serde(default)]
    pub art: Vec<String>,
}
fn start() -> String {
    "start".into()
}

type Text = &'static str;
/// Pfad und Inhalt. Meist Text, bei 2D auch Bilder
type Files = &'static [(Text, &'static [u8])];
type Picture = Option<&'static [u8]>;
/// Name, `kind.toml`, Bild, Dateien
const FOLDERS: &[(Text, Text, Picture, Files)] = include!(concat!(env!("OUT_DIR"), "/kinds.rs"));

/// Nach Namen geordnet. Dass sich jede lesen lässt, prüft der Test in `lib.rs`
pub static KINDS: LazyLock<Vec<Kind>> = LazyLock::new(|| {
    let read = |(name, about, picture, files): &(Text, Text, Picture, Files)| {
        let k: Kind = toml::from_str(about).unwrap_or_else(|e| panic!("games/{name}/kind.toml: {e}"));
        Kind { name, picture: *picture, files, ..k }
    };
    FOLDERS.iter().map(read).collect()
});
