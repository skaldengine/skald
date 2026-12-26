use super::state::Source;
use crate::{
    editor::{Cx, Editor},
    prompt::Prompt,
    toast::Tone,
};
use anyhow::{Result, ensure};
use skald_profile::{Recording, folder, names, place, read, write};
use std::path::{Path, PathBuf};

pub fn look(ed: &mut Editor) {
    ed.profile.names = names(&folder(&ed.root, &ed.game));
}
pub fn at(root: &Path, game: &str, name: &str) -> PathBuf {
    let name = name.trim().trim_matches('"');
    let own = Path::new(name);
    if own.extension().is_some() || own.components().count() > 1 { own.into() } else { place(root, game, name) }
}
pub fn clean(name: &str) -> String {
    let ok = |c: char| if c.is_alphanumeric() || "-_ ".contains(c) { c } else { '-' };
    name.trim().chars().map(ok).collect()
}
pub fn free(taken: &[String]) -> String {
    let usual = ["before", "after"].into_iter().map(String::from);
    let mut all = usual.chain((3..).map(|n| format!("recording {n}")));
    all.find(|n| !taken.contains(n)).unwrap_or_default()
}
fn tell<T>(ed: &mut Editor, r: Result<T>) -> Option<T> {
    r.map_err(|e| ed.toasts.add(Tone::Bad, format!("{e:#}"))).ok()
}
pub fn ask_name(cx: &mut Cx) {
    look(cx.ed);
    let hint = "Another recording can be compared with it later";
    let name = free(&cx.ed.profile.names);
    cx.ed.prompt = Some(Prompt::new("What is this recording called?", hint, &name, |cx, name| {
        let r = save(cx.ed, name);
        if let Some(p) = tell(cx.ed, r) {
            cx.ed.toasts.add(Tone::Good, format!("Saved as {}", p.display()));
            look(cx.ed);
        }
    }));
}
fn save(ed: &Editor, name: &str) -> Result<PathBuf> {
    let name = clean(name);
    ensure!(!name.is_empty(), "A recording needs a name, for example 'before'");
    let p = place(&ed.root, &ed.game, &name);
    ensure!(!p.exists(), "There is a recording called '{name}' already. Choose another name");
    let r = Recording { target_ms: ed.profile.target_ms(), ..ed.profile.shown().clone() };
    write(&p, &r)?;
    Ok(p)
}
pub fn ask_open(cx: &mut Cx) {
    ask(cx, "Which recording do you want to see?", |cx, name| open(cx.ed, name));
}
pub fn ask_compare(cx: &mut Cx) {
    ask(cx, "Which recording do you want to compare with?", |cx, name| compare(cx.ed, name));
}
fn ask(cx: &mut Cx, title: &str, run: fn(&mut Cx, &str)) {
    look(cx.ed);
    let newest = cx.ed.profile.names.last().cloned().unwrap_or_default();
    let hint = "Its name, or the path of a file made by 'skald perf record'";
    cx.ed.prompt = Some(Prompt::new(title, hint, &newest, run));
}
pub fn open(ed: &mut Editor, name: &str) {
    let r = read(&at(&ed.root, &ed.game, name));
    if let Some(r) = tell(ed, r) {
        ed.profile.file = Some(r);
        ed.profile.show(Source::File(name.into()));
    }
}
pub fn compare(ed: &mut Editor, name: &str) {
    let r = read(&at(&ed.root, &ed.game, name));
    if let Some(r) = tell(ed, r) {
        with(ed, name, &r);
    }
}
pub fn with(ed: &mut Editor, name: &str, r: &Recording) {
    if ed.profile.elsewhere(r) {
        let text = "This was recorded on another computer, so the times say little about your change";
        ed.toasts.add(Tone::Info, text);
    }
    ed.profile.compare(Some((name, r)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_name_is_a_recording_of_the_game_and_a_path_is_a_file() {
        let root = Path::new("w");
        assert_eq!(at(root, "yard", " before "), place(root, "yard", "before"));
        assert_eq!(at(root, "yard", "\"other/one.json\""), Path::new("other/one.json"));
    }
    #[test]
    fn names_are_offered_and_cleaned() {
        assert_eq!(free(&[]), "before");
        assert_eq!(free(&["after".into(), "before".into()]), "recording 3");
        assert_eq!(clean(" a/../b:c "), "a----b-c");
    }
}
