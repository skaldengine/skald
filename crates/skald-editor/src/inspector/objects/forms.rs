use crate::{
    asset::AssetKind,
    inspector::{hints::Hint, names, schema},
};
use skald_core::scene::object::{Field, Want};
use skald_edit::Value;
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    Plain,
    Text,
    List,
    Object,
    Objects,
    Group,
    Script,
}
#[derive(Clone, Debug)]
pub struct Line {
    pub path: String,
    pub field: schema::Field,
    pub look: Look,
    pub level: usize,
    pub must: bool,
}

#[derive(Default)]
struct Kept {
    words: HashSet<&'static str>,
    lists: Vec<&'static [&'static str]>,
    hints: Vec<&'static Hint>,
}
static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Default::default);

fn all() -> MutexGuard<'static, Kept> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}
fn word(text: &str) -> &'static str {
    let mut kept = all();
    if let Some(old) = kept.words.get(text) {
        return old;
    }
    let new: &'static str = Box::leak(text.to_string().into_boxed_str());
    kept.words.insert(new);
    new
}
fn list(words: &[String]) -> &'static [&'static str] {
    let own: Vec<&'static str> = words.iter().map(|w| word(w)).collect();
    let mut kept = all();
    if let Some(old) = kept.lists.iter().find(|l| ***l == own[..]) {
        return old;
    }
    let new: &'static [&'static str] = Box::leak(own.into_boxed_slice());
    kept.lists.push(new);
    new
}
fn maybe(hint: Hint, start: &'static str) -> Hint {
    let mut kept = all();
    let old = kept.hints.iter().find(|h| ***h == hint).copied();
    let one = old.unwrap_or_else(|| {
        let new: &'static Hint = Box::leak(Box::new(hint));
        kept.hints.push(new);
        new
    });
    Hint::Maybe(one, start)
}

pub fn lines(front: &str, fields: &[Field]) -> Vec<Line> {
    let mut out = vec![];
    walk(front, fields, 0, &mut out);
    out
}
fn walk(front: &str, fields: &[Field], level: usize, out: &mut Vec<Line>) {
    for field in fields {
        let path = if front.is_empty() { field.name.clone() } else { format!("{front}.{}", field.name) };
        out.push(line(path.clone(), field, level));
        if let Want::Group(inner) = &field.want {
            walk(&path, inner, level + 1, out);
        }
    }
}
fn line(path: String, field: &Field, level: usize) -> Line {
    let (look, hint) = shape(&path, field);
    let shown = schema::Field {
        path: if path.contains('.') { format!("={path}") } else { path.clone() },
        title: if ["pos", "rot"].contains(&path.as_str()) { names::title(&path) } else { names::plain(&path) },
        section: "",
        part: None,
        default: field.default.clone().unwrap_or_default(),
        shown: Value::Null,
        help: word(&field.help),
        hint,
    };
    Line { path, field: shown, look, level, must: field.must }
}
fn shape(path: &str, field: &Field) -> (Look, Hint) {
    let gap = field.default.is_none() && !field.must;
    let open = |hint: Hint, start: &'static str| if gap { maybe(hint, start) } else { hint };
    let hint = match &field.want {
        Want::Number => open(number(field), first_number(field)),
        Want::YesNo => open(Hint::Auto, "true"),
        Want::Vector => open(step(field), "[0, 0, 0]"),
        Want::Color => open(Hint::Color, "[1, 1, 1]"),
        Want::Choice(words) => Hint::Choice(list(words)),
        Want::Asset(kind) => match kind_of(kind) {
            Some(kind) => Hint::Asset(kind),
            None => return (Look::Text, Hint::Auto),
        },
        Want::Any if field.default.as_ref().is_some_and(|v| v.is_number() || v.is_array()) => step(field),
        Want::Table if path == "shade" => Hint::Shade,
        Want::Any | Want::Table => Hint::Free,
        Want::Text => return (Look::Text, Hint::Auto),
        Want::List => return (Look::List, field.range.as_ref().map_or(Hint::Words, |_| step(field))),
        Want::Object => return (Look::Object, Hint::Thing),
        Want::Objects => return (Look::Objects, Hint::Words),
        Want::Group(_) => return (Look::Group, Hint::Auto),
        Want::Function => return (Look::Script, Hint::Auto),
    };
    (Look::Plain, hint)
}
fn kind_of(name: &str) -> Option<AssetKind> {
    Some(match name {
        "model" => AssetKind::Model,
        "prefab" => AssetKind::Prefab,
        "character" => AssetKind::Character,
        "material" => AssetKind::Material,
        "texture" => AssetKind::Texture,
        "sound" => AssetKind::Sound,
        "sky" => AssetKind::Sky,
        "effect" => AssetKind::Effect,
        "sprite" => AssetKind::Sprite,
        _ => return None,
    })
}
fn unit(field: &Field) -> &'static str {
    match field.range.as_ref().map_or("", |r| r.unit.as_str()) {
        "" => "",
        close @ ("°" | "×" | "%") => word(close),
        apart => word(&format!(" {apart}")),
    }
}
fn step(field: &Field) -> Hint {
    let by = match field.range.as_ref().map_or("", |r| r.unit.as_str()) {
        "m" => 0.01,
        "kg" | "°" => 0.5,
        "×" => 0.005,
        _ => 0.02,
    };
    Hint::Step(by, unit(field))
}
fn number(field: &Field) -> Hint {
    let Some(range) = field.range.as_ref().filter(|r| r.least < r.most) else { return step(field) };
    let (least, most) = (range.least, range.most);
    let usual = field.default.as_ref().and_then(Value::as_f64).unwrap_or(0.0);
    let bent = least >= 0.0 && most >= 100.0 && usual > 0.0 && usual < most / 8.0;
    let (least, most, unit) = (least as f32, most as f32, unit(field));
    if bent { Hint::Log(least, most, unit) } else { Hint::Range(least, most, unit) }
}
fn first_number(field: &Field) -> &'static str {
    word(&start_number(field).to_string())
}
fn start_number(field: &Field) -> f64 {
    match field.range.as_ref().filter(|r| r.least < r.most) {
        Some(r) => 1.0f64.clamp(r.least, r.most),
        None => 1.0,
    }
}
pub fn start(field: &Field) -> Option<Value> {
    Some(match &field.want {
        Want::Number => crate::inspector::value::tidy(start_number(field)),
        Want::YesNo => true.into(),
        Want::Choice(words) => words.first()?.as_str().into(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::scene::object::{Components, look, own};

    fn check(front: &str, fields: &[Field]) {
        for (line, field) in lines(front, fields).iter().filter(|l| l.level == 0).zip(fields) {
            let free = line.look == Look::Plain && line.field.hint == Hint::Free;
            let bare = matches!(field.want, Want::Any | Want::Table);
            assert!(!free || bare, "{} has no widget of its own", line.path);
            assert!(!line.field.title.is_empty() && !line.field.help.is_empty(), "{}", line.path);
        }
    }
    #[test]
    fn every_component_of_the_engine_gets_fields_that_fit() {
        check("", &own().fields);
        check("", &look().fields);
        Components::engine().iter().for_each(|c| check(&c.name, &c.fields));
    }
    #[test]
    fn a_number_gets_the_slider_its_range_asks_for() {
        let all = Components::engine();
        let hint = |component: &str, key: &str| {
            let fields = lines(component, &all.find(component).unwrap().fields);
            fields.iter().find(|l| l.path == format!("{component}.{key}")).unwrap().field.hint
        };
        assert_eq!(hint("body", "mass"), Hint::Step(0.5, " kg"));
        assert_eq!(hint("light", "range"), Hint::Log(0.0, 200.0, " m"));
        assert_eq!(hint("light", "kind"), Hint::Choice(&["point", "spot", "rect", "disc", "tube", "mesh"]));
        assert_eq!(hint("camera", "lens.fstop"), Hint::Range(0.0, 22.0, ""));
        assert_eq!(hint("model", "name"), Hint::Asset(AssetKind::Model));
        assert!(matches!(hint("body", "gravity"), Hint::Maybe(Hint::Range(..), "1")));
    }
}
