//! `ui.toml`: Schriften, Stile, Zeichen und Tastenbeschriftungen eines Spiels.
use super::LoadingDesc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Color = [f32; 4];

#[derive(Clone, Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct KitDesc {
    /// Schriften nach Namen. `text` gilt überall, wo nichts anderes steht
    pub font: BTreeMap<String, FontDesc>,
    pub style: BTreeMap<String, StyleDesc>,
    /// Zeichen als SVG-Pfad
    pub icon: BTreeMap<String, IconDesc>,
    /// Beschriftung von Tasten: Aktion → Text
    pub key: BTreeMap<String, String>,
    /// Farben, aus denen alle fertigen Oberflächen bestehen
    pub color: BTreeMap<String, Color>,
    /// Aussehen ihrer Kästen
    #[serde(rename = "box")]
    pub boxes: BTreeMap<String, BoxDesc>,
    pub loading: LoadingDesc,
}
impl KitDesc {
    /// Was jedes Spiel schon hat, darüber das Eigene
    pub fn on_standard(self) -> Self {
        let mut s: Self = toml::from_str(include_str!("standard.toml")).unwrap_or_default();
        for (n, d) in self.style {
            let old = s.style.remove(&n).unwrap_or_default();
            s.style.insert(n, old.or(d));
        }
        for (n, d) in self.boxes {
            let old = s.boxes.remove(&n).unwrap_or_default();
            s.boxes.insert(n, old.or(d));
        }
        s.icon.extend(self.icon);
        s.color.extend(self.color);
        Self { font: self.font, key: self.key, loading: self.loading, ..s }
    }
}
#[derive(Clone, Deserialize, Default, Debug)]
#[serde(deny_unknown_fields)]
pub struct FontDesc {
    /// Dateien aus `fonts/`. Jeder Buchstabe kommt aus der ersten, die ihn hat
    pub files: Vec<String>,
    /// Strichstärke veränderlicher Schriften, 400 = normal
    #[serde(default)]
    pub weight: Option<f32>,
    /// Andere Dateien zuerst, wenn das Spiel in dieser Sprache läuft: `ja = ["NotoSansJP.ttf"]`
    #[serde(default)]
    pub language: BTreeMap<String, Vec<String>>,
}
#[derive(Clone, Deserialize, Debug)]
#[serde(untagged)]
pub enum IconDesc {
    /// Pfad in einem Kasten von 24 × 24
    Path(String),
    Sized {
        d: String,
        size: f32,
    },
}
impl IconDesc {
    pub fn path(&self) -> (&str, f32) {
        match self {
            Self::Path(d) => (d, 24.0),
            Self::Sized { d, size } => (d, *size),
        }
    }
}

/// Ein Kasten von `skald/ui`: Tafel, Knopf, Fach. Alles freiwillig
#[derive(Clone, Deserialize, Serialize, Default, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BoxDesc {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<Color>,
    /// Rand und seine Breite
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Bild aus `ui/` als Hintergrund, seine Ecken behalten `slice` Punkte ihre Größe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slice: Option<f32>,
}
impl BoxDesc {
    /// Werte aus `d`, was dort fehlt, bleibt
    fn or(self, d: Self) -> Self {
        Self {
            fill: d.fill.or(self.fill),
            line: d.line.or(self.line),
            edge: d.edge.or(self.edge),
            radius: d.radius.or(self.radius),
            back: d.back.or(self.back),
            slice: d.slice.or(self.slice),
        }
    }
}

/// Ein Stil. Was fehlt, kommt vom Stil `body`, sonst aus [`Style::default`]
#[derive(Clone, Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDesc {
    pub font: Option<String>,
    /// Höhe der Großbuchstaben bei 1080 Zeilen
    pub size: Option<f32>,
    pub color: Option<Color>,
    /// Zusätzlicher Abstand der Buchstaben in Bildpunkten
    pub spacing: Option<f32>,
    /// Zeilenabstand als Vielfaches der Größe
    pub line: Option<f32>,
    pub shadow: Option<f32>,
    /// Umrandung als Anteil der Größe, bis 0.12
    pub outline: Option<f32>,
    pub outline_color: Option<Color>,
    /// Alles in Großbuchstaben
    pub upper: Option<bool>,
    /// Fetter (über 0) oder magerer als die Schrift, bis ±0.05
    pub bold: Option<f32>,
}
impl StyleDesc {
    /// Werte aus `d`, was dort fehlt, bleibt
    fn or(self, d: Self) -> Self {
        Self {
            font: d.font.or(self.font),
            size: d.size.or(self.size),
            color: d.color.or(self.color),
            spacing: d.spacing.or(self.spacing),
            line: d.line.or(self.line),
            shadow: d.shadow.or(self.shadow),
            outline: d.outline.or(self.outline),
            outline_color: d.outline_color.or(self.outline_color),
            upper: d.upper.or(self.upper),
            bold: d.bold.or(self.bold),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub font: String,
    pub size: f32,
    pub color: Color,
    pub spacing: f32,
    pub line: f32,
    pub shadow: f32,
    pub outline: f32,
    pub outline_color: Color,
    pub upper: bool,
    pub bold: f32,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            font: "text".into(),
            size: 22.0,
            color: [1.0; 4],
            spacing: 0.0,
            line: 1.85,
            shadow: 0.6,
            outline: 0.0,
            outline_color: [0.0, 0.0, 0.0, 1.0],
            upper: false,
            bold: 0.0,
        }
    }
}
impl Style {
    /// Ändern, was die Beschreibung nennt
    pub fn with(mut self, d: &StyleDesc) -> Self {
        fn put<T: Clone>(to: &mut T, v: &Option<T>) {
            if let Some(v) = v {
                to.clone_from(v);
            }
        }
        put(&mut self.font, &d.font);
        put(&mut self.size, &d.size);
        put(&mut self.color, &d.color);
        put(&mut self.spacing, &d.spacing);
        put(&mut self.line, &d.line);
        put(&mut self.shadow, &d.shadow);
        put(&mut self.outline, &d.outline);
        put(&mut self.outline_color, &d.outline_color);
        put(&mut self.upper, &d.upper);
        put(&mut self.bold, &d.bold);
        self
    }
}
