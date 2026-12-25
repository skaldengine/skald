//! `[loading]` in `ui.toml`: wie der Ladebildschirm des Spiels aussieht. Er steht, bevor es Shader, Skripte und Szenen
//! gibt, deshalb ist er Beschreibung und kein Skript.
use super::Color;
use serde::Deserialize;

#[derive(Clone, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LoadingDesc {
    /// Überschrift statt des Namens aus `game.toml`, leer = keine
    pub title: Option<String>,
    /// Ein Satz statt dessen, was gerade geladen wird
    pub text: String,
    pub back: Option<Back>,
    pub place: Place,
    /// Abstand vom linken und vom unteren Rand, nur mit `place = "corner"`
    pub edge: [f32; 2],
    /// Zeichen aus `[icon]`, das neben dem Text atmet
    pub icon: String,
    pub bar: bool,
}
impl Default for LoadingDesc {
    fn default() -> Self {
        let (title, text, icon) = Default::default();
        Self { title, text, back: None, place: Place::Middle, edge: [96.0; 2], icon, bar: true }
    }
}
/// Hintergrund: eine Farbe oder ein Bild aus `ui/`. Ohne Angabe malt die Engine Berge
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
    /// Links unten
    Corner,
}

/// Was der Ladebildschirm sagt, mit den Schlüsseln für `texts/`. Die ersten fünf in der Reihenfolge von
/// `skald_render::LOAD`
pub const LOADING: [(&str, &str); 7] = [
    ("ui.loading_card", "Graphics card"),
    ("ui.loading_shaders", "Preparing shaders"),
    ("ui.loading_models", "Loading models"),
    ("ui.loading_textures", "Loading textures"),
    ("ui.loading_world", "Building the world"),
    ("ui.loading_ready", "Ready"),
    ("ui.loading_first", "Being set up for your graphics card. This takes a while only the first time"),
];
impl LoadingDesc {
    /// Schlüssel, wofür es ist, und Ausgangstext
    pub fn texts(&self) -> impl Iterator<Item = (String, String, String)> {
        let own = [("ui.loading_title", self.title.as_deref().unwrap_or("")), ("ui.loading_text", &self.text)];
        // Mit eigenem Satz sieht niemand die einzelnen Schritte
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
    assert_eq!(keys, ["ui.loading_text", "ui.loading_first"]);
    assert_eq!(LoadingDesc::default().texts().count(), LOADING.len());
    let p: LoadingDesc = toml::from_str("back = \"dawn\"\nplace = \"corner\"").unwrap();
    assert_eq!(p.back, Some(Back::Picture("dawn".into())));
}
