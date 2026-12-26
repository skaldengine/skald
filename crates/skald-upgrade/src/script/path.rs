use super::lex::{Code, Sort};
use crate::text::{Edits, Page};
use anyhow::Result;

const SEARCH: [&str; 5] = ["find", "gmatch", "gsub", "match", "split"];

pub fn paths(page: &mut Page) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    for i in 1..code.len() {
        if code.is(i - 1, &[".", "name"]) && whole(&code, i) {
            edits.put(code.all[i].at.clone(), "path");
        }
    }
    page.apply(edits)
}
fn whole(code: &Code, name: usize) -> bool {
    let slash = |i: usize| code.all.get(i).is_some_and(|t| t.sort == Sort::Text) && code.word(i).contains('/');
    let search = |i: usize| SEARCH.contains(&code.word(i));
    let method = code.word(name + 1) == ":" && search(name + 2) && slash(name + 4 - usize::from(slash(name + 3)));
    let first = |open: usize| code.word(open) == "(" && search(open - 1) && code.is(open - 3, &["string", "."]);
    let start = (0..name).rev().find(|k| !matches!(code.word(*k), "." | ":") && code.name(*k).is_none());
    let called = start.is_some_and(|open| open > 2 && first(open)) && code.word(name + 1) == "," && slash(name + 2);
    let equal = matches!(code.word(name + 1), "==" | "~=") && slash(name + 2);
    method || called || equal
}
