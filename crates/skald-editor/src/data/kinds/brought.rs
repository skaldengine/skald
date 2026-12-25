use super::{Kind, OTHER, Part, part};
use crate::data::words::{Word, keep, keep_list};
use skald_edit::Value;
use skald_packages::{
    Packages,
    folders::{Form, Key, Want},
};
use std::sync::{PoisonError, RwLock, RwLockReadGuard};

struct Known {
    form: Form,
    kind: &'static Kind,
    words: Vec<(&'static str, &'static [Word])>,
}
struct Shelf {
    known: Vec<Known>,
    now: Vec<usize>,
}
static SHELF: RwLock<Shelf> = RwLock::new(Shelf { known: vec![], now: vec![] });

fn shelf() -> RwLockReadGuard<'static, Shelf> {
    SHELF.read().unwrap_or_else(PoisonError::into_inner)
}
impl Shelf {
    fn all(&self) -> impl Iterator<Item = &Known> {
        self.now.iter().map(|i| &self.known[*i])
    }
}
pub fn learn(packs: &Packages) {
    let forms = packs.folders().0;
    if shelf().all().map(|k| &k.form).eq(&forms) {
        return;
    }
    let mut shelf = SHELF.write().unwrap_or_else(PoisonError::into_inner);
    shelf.now.clear();
    for form in forms {
        let old = shelf.known.iter().position(|k| k.form == form);
        let at = old.unwrap_or_else(|| {
            shelf.known.push(Known::new(form));
            shelf.known.len() - 1
        });
        shelf.now.push(at);
    }
}
pub fn of(file: &str) -> Option<&'static Kind> {
    shelf().all().find(|k| file.starts_with(k.kind.at)).map(|k| k.kind)
}
pub fn words(at: &str) -> Option<&'static [Word]> {
    if !at.starts_with("folders:") {
        return None;
    }
    shelf().all().flat_map(|k| &k.words).find(|w| w.0 == at).map(|w| w.1)
}
impl Known {
    fn new(form: Form) -> Self {
        let mut parts: Vec<Part> = vec![];
        let mut words: Vec<(&'static str, &'static [Word])> = vec![];
        for p in &form.parts {
            let at = keep(&format!("folders:{}#{}", form.dir, p.name));
            parts.push(part(keep(&p.label()), at));
            words.push((at, p.keys.iter().map(word).collect::<Vec<_>>().leak()));
        }
        let page = match &form.from {
            Some(p) if !form.page.is_empty() => format!("{p}/{}", form.page),
            _ if form.page.is_empty() => OTHER.page.into(),
            _ => form.page.clone(),
        };
        let kind = Kind {
            at: keep(&format!("{}/", form.dir)),
            title: keep(&form.title),
            page: keep(&page),
            parts: parts.leak(),
            ..OTHER
        };
        Self { form, kind: Box::leak(Box::new(kind)), words }
    }
}
fn word(key: &Key) -> Word {
    let scale = key.range.map(|[a, b]| format!("{a} to {b}"));
    let help = match scale {
        Some(scale) if key.help.is_empty() => scale,
        Some(scale) => format!("{} ({scale})", key.help),
        None => key.help.clone(),
    };
    let default = key.default.as_ref().and_then(|v| serde_json::to_value(v).ok()).unwrap_or(Value::Null);
    let texts = key.want == Want::List
        && default.as_array().is_some_and(|all| !all.is_empty() && all.iter().all(Value::is_string));
    Word {
        key: key.name.clone(),
        default,
        need: key.need,
        help: keep(&help),
        choice: keep_list(key.choice.iter().map(|c| keep(c)).collect()),
        texts,
    }
}

#[cfg(test)]
mod tests;
