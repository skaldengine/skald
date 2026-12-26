use super::lex::Code;
use crate::{
    scene::Index,
    text::{Edits, Page, quote},
};
use anyhow::Result;

pub fn find(file: &str, page: &mut Page, index: &Index) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut edits = Edits::default();
    let own = file.strip_prefix("scripts/").and_then(|f| f.strip_suffix(".luau")).map(|f| format!("scenes/{f}"));
    let own = own.filter(|scene| index.scenes.contains_key(scene));
    for i in 0..code.len() {
        let Some(old) = code.string(i + 4).filter(|_| code.is(i, &["world", ":", "find", "("])) else { continue };
        let at = code.all[i + 4].at.clone();
        if let Some(scene) = &own {
            if let Some(new) = index.mixed_up(scene, old) {
                edits.put(at, quote(&new));
            }
            continue;
        }
        for scene in index.scenes.keys() {
            if let Some(new) = index.mixed_up(scene, old) {
                let why = format!("{scene} has several objects called '{old}', write \"{new}\" for the one of before");
                page.note(at.start, why);
            }
        }
    }
    page.apply(edits)
}
