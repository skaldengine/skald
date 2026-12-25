use super::block::{Block, blocks};
use crate::text::{Edits, Entry, Page, Span, Table, above, elements, items, notes, plain, quote};
use anyhow::Result;

struct Sheet {
    text: String,
    tables: Vec<Table>,
}
struct Found {
    file: usize,
    end: usize,
    inner: String,
}

pub fn words(page: &Page) -> Vec<String> {
    let mut all = vec![];
    for table in page.tables() {
        for e in &table.entries {
            let list = match e.names().last() {
                Some("model") => vec![e.value.clone()],
                Some("tags") => elements(&page.text, &e.value),
                _ => continue,
            };
            all.extend(list.into_iter().filter_map(|w| plain(&page.text[w])));
        }
    }
    all
}

pub fn join_up(pages: &mut [Page], many: &[String]) -> Result<Vec<(String, String)>> {
    let sheets: Vec<Sheet> = pages.iter().map(|p| Sheet { text: p.text.clone(), tables: p.tables() }).collect();
    let mut edits: Vec<Edits> = pages.iter().map(|_| Edits::default()).collect();
    let mut renamed = vec![];
    for (file, sheet) in sheets.iter().enumerate() {
        for b in blocks(&sheet.tables).iter().filter(|b| b.word() == "vehicle") {
            let body = b.entry("body").and_then(|e| plain(&sheet.text[e.value.clone()])).unwrap_or_default();
            let Some(found) = find(&sheets, &body) else {
                pages[file].note(b.root.line.start, format!("the body '{body}' of this vehicle was not found"));
                continue;
            };
            let name = b.entry("name").and_then(|e| plain(&sheet.text[e.value.clone()]));
            renamed.extend(name.filter(|n| !n.is_empty() && !body.ends_with(n.as_str())).map(|n| (n, body.clone())));
            let line = format!("{}vehicle = {}\n", found.inner, vehicle(&sheet.text, b));
            edits[found.file].add_lines(&sheets[found.file].text, found.end, &line);
            edits[file].put(b.root.line.start..b.end(), wheels(&sheet.text, b, &body, &names(&sheets)));
        }
    }
    let mut full: Vec<String> = vec![];
    for (file, sheet) in sheets.iter().enumerate() {
        for (nr, t) in sheet.tables.iter().enumerate() {
            let more = sheet.tables.get(nr + 1).is_some_and(|n| !n.list && n.head.len() > 2);
            let Some(on) = lone(&sheets, &sheet.text, t).filter(|on| !more && !full.contains(on) && !many.contains(on))
            else {
                continue;
            };
            let Some(found) = find(&sheets, &on).filter(|f| f.inner.is_empty()) else { continue };
            let from = above(&sheet.text, t.line.start);
            let told: String = lines(&sheet.text, &(from..t.end()));
            let line = format!("{told}sound = {}\n", sound(&sheet.text, t));
            edits[found.file].add_lines(&sheets[found.file].text, found.end, &line);
            edits[file].cut(from..t.end());
            full.push(on);
        }
    }
    pages.iter_mut().zip(edits).try_for_each(|(page, edits)| page.apply(edits))?;
    Ok(renamed)
}

fn word(text: &str, b: &Block, key: &str) -> Option<String> {
    plain(&text[b.entry(key)?.value.clone()])
}
fn objects(sheets: &[Sheet]) -> Vec<(usize, &str, Block<'_>)> {
    let mut all = vec![];
    for (file, s) in sheets.iter().enumerate() {
        all.extend(blocks(&s.tables).into_iter().filter(|b| b.word() == "object").map(|b| (file, s.text.as_str(), b)));
    }
    all
}
fn names(sheets: &[Sheet]) -> Vec<String> {
    objects(sheets).iter().filter_map(|(_, text, b)| word(text, b, "name")).collect()
}
fn find(sheets: &[Sheet], path: &str) -> Option<Found> {
    let all = objects(sheets);
    let named = all.iter().filter_map(|(file, text, b)| Some((*file, b, word(text, b, "name")?)));
    let own = |name: &str| path == name || path.strip_prefix(name).is_some_and(|r| r.starts_with('/'));
    let (file, b, name) = named.filter(|(_, _, name)| own(name)).max_by_key(|(_, _, name)| name.len())?;
    let inner = path[name.len()..].trim_start_matches('/');
    let copy = b.entry("prefab").is_some();
    let inner = if inner.is_empty() { String::new() } else { format!("set.{}.", crate::text::key(inner)) };
    (inner.is_empty() || copy).then(|| Found { file, end: b.root.end(), inner })
}
fn table(text: &str, entries: &[&Entry]) -> String {
    let all: Vec<&str> = entries.iter().map(|e| &text[e.key_span().start..e.value.end]).collect();
    if all.is_empty() { "true".into() } else { format!("{{ {} }}", all.join(", ")) }
}
fn first(e: &Entry) -> &str {
    &e.keys[0].name
}
fn vehicle(text: &str, b: &Block) -> String {
    let own: Vec<&Entry> =
        b.root.entries.iter().filter(|e| !["name", "body", "wheel", "group"].contains(&first(e))).collect();
    table(text, &own)
}
fn lines(text: &str, range: &Span) -> String {
    let part = &text[range.clone()];
    notes(part).into_iter().map(|n| format!("{}\n", part[n].trim_end())).collect()
}
fn wheels(text: &str, b: &Block, body: &str, taken: &[String]) -> String {
    let mut all: Vec<Vec<Entry>> = vec![];
    if let Some(e) = b.entry("wheel") {
        all.extend(elements(text, &e.value).iter().map(|w| items(text, w)));
    }
    all.extend(b.subs.iter().filter(|t| t.list).map(|t| t.entries.clone()));
    let mut out = lines(text, &(b.root.line.start..b.end()));
    for (i, wheel) in all.iter().enumerate() {
        let wish = format!("{body}/wheel{}", i + 1);
        let more = (2..).map(|n| format!("{wish}_{n}"));
        let name = std::iter::once(wish.clone()).chain(more).find(|n| !taken.contains(n)).unwrap_or_default();
        let raw = |key: &str| wheel.iter().find(|e| first(e) == key).map(|e| &text[e.value.clone()]);
        out += &format!("[[object]]\nname = {}\n", quote(&name));
        out += &raw("model").map(|m| format!("model = {m}\n")).unwrap_or_default();
        out += &raw("at").map(|p| format!("pos = {p}\n")).unwrap_or_default();
        out += &raw("turn")
            .filter(|t| t.parse::<f32>() != Ok(0.0))
            .map(|t| format!("rot = [{t}, 0, 0]\n"))
            .unwrap_or_default();
        let own: Vec<&Entry> = wheel.iter().filter(|e| !["model", "at", "turn"].contains(&first(e))).collect();
        out += &format!("wheel = {}\n", table(text, &own));
        if i + 1 < all.len() {
            out += "\n";
        }
    }
    out
}
fn lone(sheets: &[Sheet], text: &str, t: &Table) -> Option<String> {
    let head: Vec<&str> = t.head.iter().map(|k| k.name.as_str()).collect();
    if head != ["sound", "emitter"] || t.entries.iter().any(|e| ["name", "path", "box"].contains(&first(e))) {
        return None;
    }
    let on = t.entries.iter().find(|e| first(e) == "on")?;
    let on = plain(&text[on.value.clone()]).filter(|on| !on.is_empty())?;
    let tagged = |text: &str, b: &Block| {
        let tags = b.entry("tags").map(|e| elements(text, &e.value)).unwrap_or_default();
        tags.into_iter().any(|t| plain(&text[t]).as_deref() == Some(on.as_str()))
    };
    let all = objects(sheets);
    let is = |text: &str, b: &Block, key: &str| word(text, b, key).as_deref() == Some(on.as_str());
    let named = all.iter().filter(|(_, text, b)| is(text, b, "name")).count();
    let many = all.iter().any(|(_, text, b)| tagged(text, b) || is(text, b, "model") && !is(text, b, "name"));
    let rows = sheets.iter().flat_map(|s| blocks(&s.tables).into_iter().map(move |b| (s.text.as_str(), b)));
    let rows = rows
        .filter(|(_, b)| b.word() == "place")
        .any(|(text, b)| word(text, &b, "model").as_deref() == Some(on.as_str()) || tagged(text, &b));
    (named == 1 && !many && !rows).then_some(on)
}
fn sound(text: &str, t: &Table) -> String {
    let own: Vec<&Entry> = t.entries.iter().filter(|e| first(e) != "on").collect();
    match own[..] {
        [one] if first(one) == "sound" => text[one.value.clone()].into(),
        _ => table(text, &own),
    }
}
