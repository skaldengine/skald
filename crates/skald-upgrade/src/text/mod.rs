mod edit;
mod scan;

pub use edit::{Edits, Page};
pub use scan::{Entry, Span, Table, above, above_with, elements, items, notes, scan};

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
