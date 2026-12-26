use crate::text::{Edits, Entry, Page, each};
use anyhow::Result;

pub fn newer(part: &str, key: &str) -> Option<&'static str> {
    Some(match (part, key) {
        ("mover" | "clip", "start") => "begin",
        ("clip", "play") => "mode",
        _ => return None,
    })
}

pub fn inner(part: &str, field: &str) -> Option<&'static str> {
    Some(match (part, field) {
        (_, "e") => "object",
        ("clip" | "door" | "hurt" | "mover" | "pickup" | "spin" | "switch", "t") => "time",
        ("door", "on") => "open",
        ("door", "locked") => "shut",
        _ => return None,
    })
}

pub fn keys(page: &mut Page, own: &[String]) -> Result<()> {
    let (text, mut edits) = (page.text.clone(), Edits::default());
    for table in page.tables() {
        let head: Vec<String> = table.head.iter().map(|k| k.name.clone()).collect();
        for e in &table.entries {
            each(&text, e, &head, &mut |way: &[String], e: &Entry| {
                let way: Vec<&str> = way.iter().map(String::as_str).collect();
                let (part, old) = match way[..] {
                    ["object" | "place", part, key] => (part, key),
                    ["object" | "place", "set", _, part, key] => (part, key),
                    _ => return,
                };
                let new = newer(part, old).filter(|_| !own.iter().any(|o| o == part));
                if let (Some(new), Some(last)) = (new, e.keys.last()) {
                    edits.put(last.at.clone(), new);
                }
            });
        }
    }
    page.apply(edits)
}
