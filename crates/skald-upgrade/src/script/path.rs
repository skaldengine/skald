use super::lex::{Code, Sort};
use crate::{
    scene::Index,
    text::{Edits, Page},
};
use anyhow::Result;

const SEARCH: [&str; 5] = ["find", "gmatch", "gsub", "match", "split"];
const OBJECTS: [&str; 7] = ["e", "who", "by", "object", "other", "entity", "hero"];

pub fn paths(page: &mut Page, index: &Index) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    for i in (2..code.len()).filter(|i| code.is(i - 1, &[".", "name"])) {
        if searched(&code, i) {
            match owner(&code, i) {
                Some(own) => edits.put(own.clone(), either(&text[own])),
                None => edits.put(code.all[i].at.clone(), "path"),
            }
        } else if equal(&code, i).is_some_and(|name| index.knows(name)) {
            edits.put(code.all[i].at.clone(), "path");
        }
    }
    page.apply(edits)
}
fn either(name: &str) -> String {
    format!("({}.path or {name})", name.trim_end_matches(".name"))
}
fn owner(code: &Code, name: usize) -> Option<crate::text::Span> {
    let mut from = name;
    while from > 1 && code.word(from - 1) == "." && code.name(from - 2).is_some() {
        from -= 2;
    }
    let whole = from < name && !matches!(code.word(from.wrapping_sub(1)), "." | ":");
    (whole && !OBJECTS.contains(&code.word(name - 2))).then(|| code.span(from, name + 1))
}
fn equal<'t>(code: &Code<'t>, name: usize) -> Option<&'t str> {
    let compared = matches!(code.word(name + 1), "==" | "~=");
    code.string(name + 2).filter(|text| compared && text.contains('/'))
}
fn searched(code: &Code, name: usize) -> bool {
    let slash = |i: usize| code.all.get(i).is_some_and(|t| t.sort == Sort::Text) && code.word(i).contains('/');
    let search = |i: usize| SEARCH.contains(&code.word(i));
    let method = code.word(name + 1) == ":" && search(name + 2) && slash(name + 4 - usize::from(slash(name + 3)));
    let first = |open: usize| code.word(open) == "(" && search(open - 1) && code.is(open - 3, &["string", "."]);
    let start = (0..name).rev().find(|k| !matches!(code.word(*k), "." | ":") && code.name(*k).is_none());
    let called = start.is_some_and(|open| open > 2 && first(open)) && code.word(name + 1) == "," && slash(name + 2);
    method || called
}
