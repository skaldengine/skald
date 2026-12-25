use serde::Deserialize;
use toml::Table;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
    pub text: f64,
    pub rtl: bool,
}
impl Size {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, text: 100.0, rtl: false }
    }
    pub fn units(&self) -> f64 {
        f64::from(self.width as f32 / (self.height as f32 / 1080.0))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Ask {
    pub style: String,
    pub font: Option<String>,
    pub size: Option<f64>,
    pub spacing: Option<f64>,
    pub line: Option<f64>,
    pub bold: Option<f64>,
    pub max: Option<f64>,
    pub even: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    Text(String),
    Number(f64),
}
impl std::fmt::Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(t) => f.write_str(t),
            Self::Number(n) => write!(f, "{n}"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub color: Table,
    #[serde(rename = "box")]
    pub boxes: Table,
}

pub trait Look {
    fn size(&self, text: &str, ask: &Ask) -> [f64; 2];
    fn style(&self, name: &str) -> Option<f64>;
    fn picture(&self, name: &str) -> Option<[f64; 2]>;
    fn theme(&self) -> Theme;
    fn say(&self, _key: &str, source: &str, get: &dyn Fn(&str) -> Option<Word>) -> String {
        let mut out = String::new();
        let mut rest = source;
        while let Some(from) = rest.find('{') {
            out += &rest[..from];
            rest = &rest[from..];
            let to = rest.find('}').map_or(rest.len(), |i| i + 1);
            let word = crate::whole(&rest[..to]).and_then(get);
            out += &word.map_or_else(|| rest[..to].to_string(), |w| w.to_string());
            rest = &rest[to..];
        }
        out + rest
    }
}
