use anyhow::Result;
use skald_core::{
    assets::Assets,
    input::Device,
    text::Kit,
    texts::{Texts, pseudo},
};
use std::sync::Arc;

const KNOWN: &str = "menu_ok";
pub const LARGE: &[u32] = &[80, 100, 125, 150];

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Tongue {
    #[default]
    Own,
    Double,
    Right,
    Other(String),
}
impl Tongue {
    pub fn all(texts: &Texts) -> Vec<Self> {
        let others = texts.languages.iter().filter(|l| **l != texts.source).cloned().map(Self::Other);
        [Self::Own].into_iter().chain(others).chain([Self::Double, Self::Right]).collect()
    }
    pub fn title(&self, texts: &Texts) -> String {
        match self {
            Self::Own => format!("Language {}", texts.source),
            Self::Other(code) => format!("Language {code}"),
            Self::Double => "Every text twice as long".into(),
            Self::Right => "From right to left".into(),
        }
    }
    fn code<'a>(&'a self, texts: &'a Texts) -> &'a str {
        match self {
            Self::Own | Self::Double => &texts.source,
            Self::Right => "xr",
            Self::Other(code) => code,
        }
    }
}

#[derive(Clone)]
pub struct Voice {
    pub kit: Arc<Kit>,
    pub texts: Arc<Texts>,
    pub twice: bool,
}
impl Voice {
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.kit, &other.kit) && Arc::ptr_eq(&self.texts, &other.texts) && self.twice == other.twice
    }
    pub fn name_keys(&self, a: &Assets) {
        if self.kit.key_label(KNOWN) == KNOWN.to_uppercase() {
            let code = self.kit.language();
            let own = code.is_empty() || pseudo::is(&code);
            self.kit.name_keys(keys(a, if own { &a.texts.source } else { &code }));
        }
    }
    fn new(a: &Assets, code: &str, twice: bool) -> Result<Self> {
        let kit = Kit::load(a, a.font.clone())?;
        kit.set_language(code);
        let texts = Texts::load(a)?;
        texts.select(code, &[])?;
        Ok(Self { kit: Arc::new(kit), texts: Arc::new(texts), twice })
    }
}
fn keys(a: &Assets, lang: &str) -> std::collections::BTreeMap<String, String> {
    let (d, s) = (&a.desk, &a.desk.settings);
    let label = |k: &String| d.machine.key_name(Device::Keys, k, false, lang);
    s.actions.list.iter().filter_map(|x| Some((x.name.clone(), label(s.bound(x, Device::Keys).first()?)))).collect()
}

struct Made {
    code: String,
    kit: Arc<Kit>,
    texts: Arc<Texts>,
    voice: Result<Voice, String>,
}
#[derive(Default)]
pub struct Voices(Option<Made>);
impl Voices {
    pub fn of(&mut self, a: &Assets, tongue: &Tongue) -> Result<Voice, String> {
        let (code, twice) = (tongue.code(&a.texts), *tongue == Tongue::Double);
        let speaks = |now: String| now == code || now.is_empty() && code == a.texts.source;
        if speaks(a.kit.language()) && speaks(a.texts.language()) {
            return Ok(Voice { kit: a.kit.clone(), texts: a.texts.clone(), twice });
        }
        let same = |m: &Made| m.code == code && Arc::ptr_eq(&m.kit, &a.kit) && Arc::ptr_eq(&m.texts, &a.texts);
        if !self.0.as_ref().is_some_and(same) {
            let voice = Voice::new(a, code, false).map_err(|e| format!("{e:#}"));
            self.0 = Some(Made { code: code.into(), kit: a.kit.clone(), texts: a.texts.clone(), voice });
        }
        self.0.as_ref().unwrap().voice.clone().map(|v| Voice { twice, ..v })
    }
}

#[test]
fn a_game_offers_its_languages_and_two_for_trying() {
    let mut texts = Texts::default();
    texts.languages.push("de".into());
    let titles: Vec<String> = Tongue::all(&texts).iter().map(|t| t.title(&texts)).collect();
    assert_eq!(titles, ["Language en", "Language de", "Every text twice as long", "From right to left"]);
    assert_eq!((Tongue::Right.code(&texts), Tongue::Double.code(&texts)), ("xr", "en"));
}
