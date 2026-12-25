mod edit;
mod scan;

pub use edit::{Edits, Page};
pub use scan::{Entry, Span, Table, above, above_with, elements, items, notes, scan};

pub fn each(text: &str, e: &Entry, above: &[String], f: &mut dyn FnMut(&[String], &Span)) {
    let way: Vec<String> = above.iter().cloned().chain(e.names().map(String::from)).collect();
    f(&way, &e.value);
    let inner = |span: &Span, f: &mut dyn FnMut(&[String], &Span)| {
        items(text, span).iter().for_each(|i| each(text, i, &way, f));
    };
    match text.as_bytes().get(e.value.start) {
        Some(b'{') => inner(&e.value, f),
        Some(b'[') => {
            let tables = elements(text, &e.value).into_iter().filter(|s| text[s.clone()].starts_with('{'));
            tables.for_each(|s| inner(&s, f));
        }
        _ => {}
    }
}
pub fn plain(raw: &str) -> Option<String> {
    let table: toml::Table = format!("x = {raw}").parse().ok()?;
    table.get("x")?.as_str().map(String::from)
}
pub fn quote(name: &str) -> String {
    toml::Value::from(name).to_string()
}
pub fn key(name: &str) -> String {
    let bare = !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'));
    if bare { name.into() } else { quote(name) }
}
pub fn keys(names: &[String]) -> String {
    names.iter().map(|n| key(n)).collect::<Vec<_>>().join(".")
}
