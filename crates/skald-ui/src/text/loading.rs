use super::Color;
use serde::Deserialize;

#[derive(Clone, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LoadingDesc {
    pub title: Option<String>,
    pub text: String,
    pub back: Option<Back>,
    pub place: Place,
    pub edge: [f32; 2],
    pub icon: String,
    pub bar: bool,
}
impl Default for LoadingDesc {
    fn default() -> Self {
        let (title, text, icon) = Default::default();
        Self { title, text, back: None, place: Place::Middle, edge: [96.0; 2], icon, bar: true }
    }
}
#[derive(Clone, Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Back {
    Color(Color),
    Plain([f32; 3]),
    Picture(String),
}
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Middle,
    Corner,
}

pub const LOADING: [(&str, &str); 8] = [
    ("ui.loading_card", "Graphics card"),
    ("ui.loading_shaders", "Preparing shaders"),
    ("ui.loading_models", "Loading models"),
    ("ui.loading_textures", "Loading textures"),
    ("ui.loading_world", "Building the world"),
    ("ui.loading_ready", "Ready"),
    ("ui.loading_first", "Being set up for your graphics card. This takes a while only the first time"),
    ("ui.loading_left", "{minutes, plural, one {About a minute left} other {About # minutes left}}"),
];
impl LoadingDesc {
    pub fn texts(&self) -> impl Iterator<Item = (String, String, String)> {
        let own = [("ui.loading_title", self.title.as_deref().unwrap_or("")), ("ui.loading_text", &self.text)];
        let steps = if self.text.is_empty() { &LOADING[..] } else { &LOADING[6..] };
        let all = own.into_iter().chain(steps.iter().copied()).filter(|t| !t.1.is_empty());
        all.map(|(k, t)| (k.into(), "loading screen".into(), t.into())).collect::<Vec<_>>().into_iter()
    }
}

#[test]
fn a_game_says_what_its_loading_screen_shows() {
    let d: LoadingDesc = toml::from_str("title = \"\"\ntext = \"Into the hills\"\nback = [0, 0, 0]").unwrap();
    assert!(d.bar && d.back == Some(Back::Plain([0.0; 3])) && d.place == Place::Middle);
    let keys: Vec<_> = d.texts().map(|t| t.0).collect();
    assert_eq!(keys, ["ui.loading_text", "ui.loading_first", "ui.loading_left"]);
    assert_eq!(LoadingDesc::default().texts().count(), LOADING.len());
    let p: LoadingDesc = toml::from_str("back = \"dawn\"\nplace = \"corner\"").unwrap();
    assert_eq!(p.back, Some(Back::Picture("dawn".into())));
}
