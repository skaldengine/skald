use skald_core::{
    assets::Assets,
    text::{Flow, Kit},
    texts::{Arg, Texts},
};
use skald_screen::{Ask, Is, Kind, Look, Screen, Theme, Use, What, Word, key};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use toml::{Table, Value};

pub struct Sizer {
    kit: Arc<Kit>,
    texts: Arc<Texts>,
    theme: Theme,
}
impl Sizer {
    pub fn new(kit: Arc<Kit>, texts: Arc<Texts>, s: &Screen) -> Self {
        let mut color = Table::try_from(&kit.desc.color).unwrap_or_default();
        for name in s.named(What::Color) {
            color.entry(name).or_insert_with(|| Value::from([1.0, 0.0, 1.0, 1.0].to_vec()));
        }
        let mut boxes = Table::try_from(&kit.desc.boxes).unwrap_or_default();
        for name in s.named(What::Box) {
            boxes.entry(name).or_insert_with(|| Value::Table(Table::new()));
        }
        Self { theme: Theme { color, boxes }, kit, texts }
    }
}
impl Look for Sizer {
    fn size(&self, text: &str, ask: &Ask) -> [f64; 2] {
        let Ok(mut s) = self.kit.style(&ask.style).or_else(|_| self.kit.style("")) else { return [0.0; 2] };
        let put = |to: &mut f32, v: Option<f64>| *to = v.map_or(*to, |v| v as f32);
        put(&mut s.size, ask.size);
        put(&mut s.spacing, ask.spacing);
        put(&mut s.line, ask.line);
        put(&mut s.bold, ask.bold);
        s.font = ask.font.clone().unwrap_or(s.font);
        let max = ask.max.map_or(f32::INFINITY, |v| v as f32);
        let l = self.kit.layout(text, &s, Flow { max, even: ask.even, ..Default::default() });
        [l.w.into(), l.h.into()]
    }
    fn style(&self, name: &str) -> Option<f64> {
        Some(self.kit.style(name).map_or(22.0, |s| s.size.into()))
    }
    fn picture(&self, name: &str) -> Option<[f64; 2]> {
        Some(self.kit.pictures.get(name).map_or([160.0, 90.0], |s| s.size.map(f64::from)))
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
        self.texts.get(key, Some(source), &named)
    }
}

pub fn values(s: &Screen) -> Table {
    if let Some(own) = &s.preview {
        return own.clone();
    }
    let mut out = Table::new();
    for u in s.uses().into_iter().filter(|u| u.what == What::Value) {
        let is = u.block.and_then(|b| key(s.blocks[b].kind, u.key)).map(|k| k.is);
        let own = match is {
            Some(Is::Each) => Value::Array(vec![Value::Table(Table::new()); 3]),
            Some(Is::Flag) => Value::from(true),
            Some(Is::Number) if u.block.is_some_and(|b| s.blocks[b].kind == Kind::Bar) => Value::from(0.6),
            Some(Is::Number | Is::Count | Is::Size) => Value::from(1),
            Some(Is::Color) => Value::from("accent"),
            _ => continue,
        };
        out.entry(u.name).or_insert(own);
    }
    out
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
