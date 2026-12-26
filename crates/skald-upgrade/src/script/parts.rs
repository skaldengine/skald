use super::lex::Code;
use crate::{
    scene::part_name,
    text::{Edits, Page, above_with, quote},
};
use anyhow::Result;

const MISSING: [&str; 5] = ["by", "other", "target", "killer", "victim"];
const THERE: [&str; 4] = ["who", "object", "e", "hero"];
const BEFORE: [&str; 11] = ["=", "return", "if", "elseif", "while", "until", "and", "or", "(", ",", "{"];
const AFTER: [&str; 13] = ["==", "~=", "<", ">", "<=", ">=", "..", "+", "-", "*", "/", "%", "//"];

pub fn parts(page: &mut Page) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    let aliases: Vec<(usize, &str)> = (0..code.len()).filter_map(|i| alias(&code, i)).collect();
    for (at, name) in aliases {
        let mut left = 0;
        for i in at + 4..code.len() {
            let free = code.name(i) == Some(name) && !matches!(code.word(i - 1), "." | ":");
            if !free || code.is(i, &["_", "="]) && inside_table(&code, i) {
                continue;
            }
            if let Err(why) = call(&code, i, &mut edits) {
                page.note(code.all[i].at.start, why);
                left += 1;
            }
        }
        if left == 0 {
            line(&text, &code, at, &mut edits);
        }
    }
    page.apply(edits)
}
fn alias<'t>(code: &Code<'t>, i: usize) -> Option<(usize, &'t str)> {
    let asks = code.is(i, &["local", "_", "=", "require"]);
    let paren = usize::from(code.word(i + 4) == "(");
    (asks && code.string(i + 4 + paren) == Some("skald/parts")).then(|| (i, code.word(i + 1)))
}
fn line(text: &str, code: &Code, at: usize, edits: &mut Edits) {
    let paren = usize::from(code.word(at + 4) == "(");
    let all = code.span(at, at + 5 + 2 * paren);
    let end = text[all.end..].find('\n').map_or(text.len(), |n| all.end + n + 1);
    let start = text[..all.start].rfind('\n').map_or(0, |n| n + 1);
    let alone = text[start..all.start].trim().is_empty() && text[all.end..end].trim().is_empty();
    if alone && above_with(text, start, "--") == start {
        let blank = |from: usize| text[from..].starts_with('\n');
        let both = blank(end) && (start == 0 || text[..start].ends_with("\n\n"));
        edits.cut(start..end + usize::from(both));
    } else {
        edits.cut(if alone { start..end } else { all });
    }
}
fn inside_table(code: &Code, i: usize) -> bool {
    matches!(code.word(i.wrapping_sub(1)), "{" | "," | ";")
}

fn call(code: &Code, i: usize, edits: &mut Edits) -> Result<(), String> {
    let name = code.word(i);
    if !(code.word(i + 1) == "." && code.word(i + 3) == "(") {
        return Err(format!("the module {name} is used as a value here, write objects and components instead"));
    }
    let what = code.word(i + 2);
    let args = code.parts(i + 3);
    let start = code.all[i].at.start;
    let method = |edits: &mut Edits, word: &str| {
        let (first, second) = (args[0], args[1]);
        let (before, after) = target(code, first)?;
        let end = code.after(i + 3);
        let before = match (word, may_miss(code, first)) {
            ("get", Some(who)) if before.is_empty() && !matches!(code.word(end), "." | ":" | "[") => {
                let open = if stands_alone(code, i, end) { "" } else { "(" };
                if !open.is_empty() {
                    edits.add(code.all[end - 1].at.end, ")");
                }
                format!("{open}{who} and ")
            }
            _ => before.into(),
        };
        edits.put(start..code.all[first.0].at.start, before);
        let from = code.all[first.1 - 1].at.end..code.all[second.0].at.start;
        edits.put(from, format!("{after}:{word}("));
        part(code, second, edits);
        Ok(())
    };
    match (what, args.len()) {
        ("of", 2) => method(edits, "get"),
        ("add", 2 | 3) => method(edits, "add"),
        ("remove", 2) => method(edits, "drop"),
        ("all", 1) => {
            edits.put(code.span(i, i + 3), "world:components");
            part(code, args[0], edits);
            Ok(())
        }
        ("signal", _) => {
            edits.put(code.span(i, i + 3), "signal");
            Ok(())
        }
        _ => Err(format!("{name}.{what} has no new form, it goes on working through skald/parts")),
    }
}
fn may_miss<'t>(code: &Code<'t>, (from, to): (usize, usize)) -> Option<&'t str> {
    let chain = (from..to).all(|i| if (i - from) % 2 == 0 { code.name(i).is_some() } else { code.word(i) == "." });
    let last = code.word(to - 1);
    let misses = if to == from + 1 { MISSING.contains(&last) } else { !THERE.contains(&last) };
    (chain && misses).then(|| &code.text[code.span(from, to)])
}
fn stands_alone(code: &Code, from: usize, end: usize) -> bool {
    let before = from.checked_sub(1).map_or("", |i| code.word(i));
    BEFORE.contains(&before) && !AFTER.contains(&code.word(end))
}
fn part(code: &Code, (from, to): (usize, usize), edits: &mut Edits) {
    let old = code.string(from).filter(|_| to == from + 1);
    if let Some(new) = old.map(part_name).filter(|new| Some(new.as_str()) != old) {
        edits.put(code.all[from].at.clone(), quote(&new));
    }
}
fn target(code: &Code, (from, to): (usize, usize)) -> Result<(&'static str, &'static str), String> {
    if to == from + 1 && (code.string(from).is_some() || code.word(from).starts_with('`')) {
        return Ok(("world:find(", ")"));
    }
    let mut i = from;
    if code.name(i).is_none() {
        return Err("the first value is put together here, write it as a name of its own".into());
    }
    i += 1;
    while i < to {
        match code.word(i) {
            "." | ":" if code.name(i + 1).is_some() => i += 2,
            "(" | "[" | "{" => i = code.after(i),
            _ => return Err("the first value is put together here, write it as a name of its own".into()),
        }
    }
    let named = to == from + 1 && is_text(code, from);
    Ok(if named { ("world:find(", ")") } else { ("", "") })
}
fn is_text(code: &Code, at: usize) -> bool {
    let name = code.word(at);
    let texts = |i: usize| code.word(i) == "{" && code.string(i + 1).is_some() && code.word(i + 2) != "=";
    let list = |i: usize| {
        let made = |k: &usize| code.is(*k, &["local", code.word(i), "="]) && texts(k + 3);
        texts(i) || (code.name(i).is_some() && (0..i).any(|k| made(&k)))
    };
    let from = (0..at).rev().find_map(|i| {
        if code.is(i, &["local", name, "="]) {
            return Some(code.string(i + 3).is_some() || code.word(i + 3).starts_with('`'));
        }
        let looped = code.word(i) == "for" && code.word(i + 4) == "in";
        if looped && code.word(i + 3) == name {
            return Some(list(i + 5));
        }
        if looped && code.word(i + 1) == name {
            return Some(false);
        }
        None
    });
    from.unwrap_or(false)
}
