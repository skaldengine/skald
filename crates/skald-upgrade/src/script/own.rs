use super::{lex::Code, taken::taken};
use crate::text::{Edits, Page};
use anyhow::Result;

const FROM: &str = "scripts/parts/";
const KINDS: [&str; 10] =
    ["any", "number", "string", "boolean", "vector", "list", "table", "function", "buffer", "thread"];

pub fn moved(file: &str) -> Option<String> {
    let word = part(file)?;
    let end = &file[FROM.len() + word.len()..];
    Some(format!("scripts/components/{}{end}", crate::scene::part_name(word)))
}
pub fn part(file: &str) -> Option<&str> {
    Some(file.strip_prefix(FROM)?.split_once('.')?.0)
}

pub fn component(page: &mut Page) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    let last = (0..code.len()).rev().find(|i| code.word(*i) == "return");
    match last.filter(|i| *i + 1 < code.len()) {
        Some(i) => {
            taken(page, &code, i + 1);
            edits.add(code.all[i + 1].at.start, "old_part(");
            edits.add(code.all[code.len() - 1].at.end, ")");
            page.note(
                code.all[i].at.start,
                "runs as before through old_part, write it anew as a component when you can",
            );
        }
        None => page.note(0, "this part returns nothing, write it anew as a component"),
    }
    for i in 2..code.len() {
        let asks = matches!(code.word(i), "need" | "may") && code.word(i - 1) == "." && code.word(i + 1) == "(";
        let Some(kind) = code.string(i + 2).filter(|k| asks && KINDS.contains(k)) else { continue };
        edits.cut(code.span(i - 2, i));
        let new = match kind {
            "string" => "text",
            "boolean" => "yes_no",
            "buffer" | "thread" => "any",
            same => same,
        };
        if new != kind {
            edits.put(code.all[i + 2].at.clone(), format!("\"{new}\""));
        }
    }
    page.apply(edits)
}
pub fn requires(page: &mut Page, vehicles: &[(String, String)]) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    for i in 0..code.len() {
        let Some(word) = code.string(i) else { continue };
        let asked = i > 0 && (code.word(i - 1) == "require" || (i > 1 && code.is(i - 2, &["require", "("])));
        let part = word.strip_prefix("parts/").filter(|_| asked).map(crate::scene::part_name);
        let car = i > 1 && code.is(i - 2, &["vehicle", "("]);
        let new = vehicles.iter().find(|v| car && v.0 == word).map(|v| v.1.clone());
        if let Some(new) = part.map(|p| format!("components/{p}")).or(new) {
            edits.put(code.all[i].at.clone(), format!("\"{new}\""));
        }
    }
    page.apply(edits)
}
