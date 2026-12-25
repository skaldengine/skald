use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    #[serde(skip)]
    pub name: &'static str,
    pub title: String,
    pub about: String,
    #[serde(default = "start")]
    pub scene: String,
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
    #[serde(default)]
    pub stock: BTreeMap<String, String>,
    #[serde(default)]
    pub art: Vec<String>,
}
fn start() -> String {
    "start".into()
}

type Text = &'static str;
type Files = &'static [(Text, &'static [u8])];
type Picture = Option<&'static [u8]>;
const FOLDERS: &[(Text, Text, Picture, Files)] = include!(concat!(env!("OUT_DIR"), "/kinds.rs"));

pub static KINDS: LazyLock<Vec<Kind>> = LazyLock::new(|| {
    let read = |(name, about, picture, files): &(Text, Text, Picture, Files)| {
        let k: Kind = toml::from_str(about).unwrap_or_else(|e| panic!("games/{name}/kind.toml: {e}"));
        Kind { name, picture: *picture, files, ..k }
    };
    FOLDERS.iter().map(read).collect()
});
