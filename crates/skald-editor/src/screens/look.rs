use super::tongue::Voice;
use skald_core::{assets::Assets, text::Flow, texts::Arg};
use skald_screen::{Ask, Look, Screen, Theme, Use, What, Word};
use std::collections::{BTreeMap, BTreeSet};
use toml::{Table, Value};

pub struct Sizer {
    voice: Voice,
    theme: Theme,
}
impl Sizer {
    pub fn new(voice: Voice, s: &Screen) -> Self {
        let kit = &voice.kit;
        let mut color = Table::try_from(&kit.desc.color).unwrap_or_default();
        for name in s.named(What::Color) {
            color.entry(name).or_insert_with(|| Value::from([1.0, 0.0, 1.0, 1.0].to_vec()));
        }
        let mut boxes = Table::try_from(&kit.desc.boxes).unwrap_or_default();
        for name in s.named(What::Box) {
            boxes.entry(name).or_insert_with(|| Value::Table(Table::new()));
        }
        Self { theme: Theme { color, boxes }, voice }
    }
}
impl Look for Sizer {
    fn size(&self, text: &str, ask: &Ask) -> [f64; 2] {
        let kit = &self.voice.kit;
        let Ok(mut s) = kit.style(&ask.style).or_else(|_| kit.style("")) else { return [0.0; 2] };
        let put = |to: &mut f32, v: Option<f64>| *to = v.map_or(*to, |v| v as f32);
        put(&mut s.size, ask.size);
        put(&mut s.spacing, ask.spacing);
        put(&mut s.line, ask.line);
        put(&mut s.bold, ask.bold);
        s.font = ask.font.clone().unwrap_or(s.font);
        let max = ask.max.map_or(f32::INFINITY, |v| v as f32);
        let l = kit.layout(text, &s, Flow { max, even: ask.even, ..Default::default() });
        [l.w.into(), l.h.into()]
    }
    fn style(&self, name: &str) -> Option<f64> {
        Some(self.voice.kit.style(name).map_or(22.0, |s| s.size.into()))
    }
    fn picture(&self, name: &str) -> Option<[f64; 2]> {
        Some(self.voice.kit.pictures.get(name).map_or([160.0, 90.0], |s| s.size.map(f64::from)))
    }
    fn theme(&self) -> Theme {
        self.theme.clone()
    }
    fn say(&self, key: &str, source: &str, get: &dyn Fn(&str) -> Option<Word>) -> String {
        let named = |name: &str| match get(name) {
            Some(Word::Text(t)) => Some(Arg::Text(t)),
            Some(Word::Number(n)) => Some(Arg::Number(n)),
            None => Some(Arg::Text(format!("{{{name}}}"))),
        };
        let text = self.voice.texts.get(key, Some(source), &named);
        if self.voice.twice { format!("{text} {text}") } else { text }
    }
}

pub fn values(s: &Screen) -> Table {
    s.preview.clone().unwrap_or_else(|| s.samples(false))
}
pub fn names(a: &Assets, what: What) -> Vec<&str> {
    fn of<'a, T>(all: &'a BTreeMap<String, T>, more: &[&'a str]) -> Vec<&'a str> {
        all.keys().map(String::as_str).chain(more.iter().copied()).collect()
    }
    let d = &a.kit.desc;
    let all = match what {
        What::Value | What::Function => vec![],
        What::Style => of(&d.style, &["body"]),
        What::Font => of(&d.font, &["text"]),
        What::Icon => of(&d.icon, &[]),
        What::Color => of(&d.color, &[]),
        What::Box => of(&d.boxes, &["button"]),
        What::Picture => of(&a.kit.pictures, &[]),
        What::Action => a.desk.settings.actions.names(),
    };
    BTreeSet::from_iter(all).into_iter().collect()
}
pub fn missing(a: &Assets, u: &Use) -> Option<String> {
    let text = match u.what {
        What::Value | What::Function => return None,
        What::Style => "ui.toml has no style",
        What::Font => "ui.toml has no font",
        What::Icon => "ui.toml has no icon",
        What::Color => "ui.toml has no color",
        What::Box => "ui.toml has no box",
        What::Picture => "ui/ has no picture",
        What::Action => "there is no action",
    };
    let have = names(a, u.what);
    if u.name.is_empty() || have.contains(&u.name.as_str()) {
        return None;
    }
    let all = if have.is_empty() { String::new() } else { format!(". Available: {}", have.join(", ")) };
    Some(format!("{text} '{}'{all}", u.name))
}
