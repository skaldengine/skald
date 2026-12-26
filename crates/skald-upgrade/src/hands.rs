use crate::text::{Edits, Entry, Page, each, plain, quote};
use anyhow::Result;

pub fn hand(old: &str) -> Option<&'static str> {
    Some(match old {
        "hand" => "hand_r",
        "hand_links" | "hand_left" => "hand_l",
        "hand_r" => "bone:hand_r",
        "hand_l" => "bone:hand_l",
        _ => return None,
    })
}

fn new(way: &[String], old: &str) -> Option<String> {
    let way: Vec<&str> = way.iter().map(String::as_str).collect();
    match way[..] {
        ["nav", "spot", "bone"] => hand(old).map(Into::into),
        ["track", "key", "on"] => {
            let (thing, bone) = old.split_once(':')?;
            Some(format!("{thing}:{}", hand(bone)?))
        }
        _ => None,
    }
}

pub fn hands(page: &mut Page) -> Result<()> {
    let (text, mut edits) = (page.text.clone(), Edits::default());
    for table in page.tables() {
        let head: Vec<String> = table.head.iter().map(|k| k.name.clone()).collect();
        for e in &table.entries {
            each(&text, e, &head, &mut |way: &[String], e: &Entry| {
                let value = &e.value;
                let old = text[value.clone()].starts_with(['"', '\'']).then(|| plain(&text[value.clone()])).flatten();
                if let Some(new) = old.and_then(|old| new(way, &old)) {
                    edits.put(value.clone(), quote(&new));
                }
            });
        }
    }
    page.apply(edits)
}
