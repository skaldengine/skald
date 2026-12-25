use super::LoadingDesc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Color = [f32; 4];

#[derive(Clone, Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct KitDesc {
    pub font: BTreeMap<String, FontDesc>,
    pub style: BTreeMap<String, StyleDesc>,
    pub icon: BTreeMap<String, IconDesc>,
    pub key: BTreeMap<String, String>,
    pub color: BTreeMap<String, Color>,
    #[serde(rename = "box")]
    pub boxes: BTreeMap<String, BoxDesc>,
    pub loading: LoadingDesc,
}
impl KitDesc {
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
    pub files: Vec<String>,
    #[serde(default)]
    pub weight: Option<f32>,
    #[serde(default)]
    pub language: BTreeMap<String, Vec<String>>,
}
#[derive(Clone, Deserialize, Debug)]
#[serde(untagged)]
pub enum IconDesc {
    Path(String),
    Sized { d: String, size: f32 },
}
impl IconDesc {
    pub fn path(&self) -> (&str, f32) {
        match self {
            Self::Path(d) => (d, 24.0),
            Self::Sized { d, size } => (d, *size),
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Default, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BoxDesc {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slice: Option<f32>,
}
impl BoxDesc {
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

#[derive(Clone, Deserialize, Default, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct StyleDesc {
    pub font: Option<String>,
    pub size: Option<f32>,
    pub color: Option<Color>,
    pub spacing: Option<f32>,
    pub line: Option<f32>,
    pub shadow: Option<f32>,
    pub outline: Option<f32>,
    pub outline_color: Option<Color>,
    pub upper: Option<bool>,
    pub bold: Option<f32>,
}
impl StyleDesc {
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
