use super::{
    block::blocks,
    index::{Index, Space},
};
use crate::text::{Edits, Entry, Page, Span, above, elements, items, plain, quote};
use anyhow::Result;

pub fn names(page: &mut Page, index: &Index, space: &Space, file: usize) -> Result<()> {
    let tables = page.tables();
    let (text, mut edits) = (page.text.clone(), Edits::default());
    for (name, at, line) in &space.folders {
        if *at == file {
            edits.add(above(&text, *line), format!("[[object]]\nname = {}\n\n", quote(name)));
        }
    }
    for b in blocks(&tables) {
        let Some(thing) = space.at(file, b.root.line.start).filter(|t| t.kind.is_object()) else { continue };
        let (name, group) = (b.entry("name"), b.entry("group"));
        match (name, group) {
            (Some(n), _) if thing.new.is_empty() => edits.drop_entry(&text, n),
            (Some(n), _) if thing.renamed() => edits.put(n.value.clone(), quote(&thing.new)),
            (None, Some(g)) if thing.renamed() => {
                edits.put(g.key_span(), "name");
                edits.put(g.value.clone(), quote(&thing.new));
                continue;
            }
            _ => {}
        }
        if let Some(g) = group {
            edits.drop_entry(&text, g);
        }
    }
    for (at, new) in references(&text, index, space) {
        edits.put(at, quote(&new));
    }
    for (_, line, why) in space.told.iter().filter(|t| t.0 == file) {
        page.note(*line, why.clone());
    }
    page.apply(edits)
}

fn references(text: &str, index: &Index, space: &Space) -> Vec<(Span, String)> {
    let tables = crate::text::scan(text);
    let mut all = vec![];
    let mut look = |value: &Span| {
        let list = text[value.clone()].starts_with('[');
        let words = if list { elements(text, value) } else { vec![value.clone()] };
        for at in words {
            let old = plain(&text[at.clone()]);
            let new = old.as_ref().and_then(|o| index.path(space, o)).filter(|n| Some(n) != old.as_ref());
            all.extend(new.map(|n| (at, n)));
        }
    };
    let copies = |t: &crate::text::Table| t.head.first().is_some_and(|h| h.name == "prefab");
    for table in tables.iter().filter(|t| !copies(t)) {
        for e in &table.entries {
            let head: Vec<&str> = table.head.iter().map(|k| k.name.as_str()).collect();
            each(text, e, &head.iter().map(|h| h.to_string()).collect::<Vec<_>>(), &mut |way, value| {
                if points(way) {
                    look(value);
                }
            });
        }
    }
    all
}
fn each(text: &str, e: &Entry, above: &[String], f: &mut dyn FnMut(&[String], &Span)) {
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
fn points(way: &[String]) -> bool {
    let way: Vec<&str> = way.iter().map(String::as_str).collect();
    matches!(
        way[..],
        ["joint" | "rope", "a" | "b"]
            | ["cloth", "pin", "to"]
            | ["scatter", "on"]
            | ["camera", "focus_on"]
            | ["sound", "emitter", "on"]
            | ["vehicle", "body"]
            | ["entity" | "place", "parts", _, "needs"]
    )
}
