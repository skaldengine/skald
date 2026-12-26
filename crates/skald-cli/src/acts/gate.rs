use super::{large::agents, line::Line, permit, permit::Wish, voice};
use crate::{cli::tree, dev, place::Place};
use anyhow::{Result, bail};
use serde_json::Value;
use skald_core::files::Workspace;
use skald_edit::actions::{Review, Who};
use skald_editor::review::{ASKED, Errand};

const LONGEST: usize = 90;

const WRITES: &[(&str, &str)] = &[
    ("assets add", ""),
    ("compare", "--accept"),
    ("effect new", ""),
    ("import", ""),
    ("land sketch", ""),
    ("material new", ""),
    ("model new", ""),
    ("package clean", "--apply"),
    ("recipe", "--save"),
    ("scene add", ""),
    ("scene copy", ""),
    ("scene delete", ""),
    ("scene format", ""),
    ("scene move", ""),
    ("scene prefab", ""),
    ("scene set", ""),
    ("scene split", ""),
    ("scene unpack", ""),
    ("sim bake", ""),
    ("sim plan", ""),
    ("sound new", ""),
    ("text export", ""),
    ("text ids", ""),
    ("text import", ""),
    ("track heights", ""),
    ("upgrade", ""),
    ("voice", ""),
];

pub fn writes(command: &str) -> bool {
    WRITES.iter().any(|w| w.0 == command)
}
fn does(command: &str, words: &[String]) -> bool {
    let has = |flag: &str| words.iter().any(|w| w == flag);
    let is = |w: &&(&str, &str)| w.0 == command && (w.1.is_empty() || has(w.1));
    WRITES.iter().any(|w| is(&w)) && !["--dry", "--help", "-h"].iter().any(|flag| has(flag))
}
fn is_asked_first(root: &Workspace, game: &str) -> bool {
    std::env::var_os(ASKED).is_none()
        && voice::author().kind == Who::Agent
        && agents().review == Review::Ask
        && dev::edits(root, game)
}
pub fn held(here: &Place, command: &str) -> Result<Option<Value>> {
    let Some(game) = here.game().ok().filter(|_| writes(command)) else { return Ok(None) };
    let words = voice::words().into_iter().skip(1).map(|w| w.to_string_lossy().into_owned()).collect();
    held_as(&here.root, game, command, words)
}
pub fn held_as(root: &Workspace, game: &str, command: &str, words: Vec<String>) -> Result<Option<Value>> {
    if !does(command, &words) || !is_asked_first(root, game) {
        return Ok(None);
    }
    let about = tree::leaves().into_iter().find(|l| l.name == command).map(|l| l.about).unwrap_or_default();
    let errand = Errand { at: std::env::current_dir()?, words: words.clone() };
    permit::send(root, Wish { label: label(words), about: vec![about], errand, ..Wish::default() })
}
pub fn refuse(root: &Workspace, game: &str, command: &str) -> Result<()> {
    if writes(command) && is_asked_first(root, game) {
        bail!(
            "here the human looks at every change first, and this older command cannot wait for that. Say it on the \
             command line, there it can: skald {command}"
        );
    }
    Ok(())
}
fn label(words: Vec<String>) -> String {
    let said = Line::read(words).words.join(" ");
    let short: String = said.chars().take(LONGEST).collect();
    let more = if short.len() < said.len() { " …" } else { "" };
    format!("Run: {short}{more}")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn words(line: &str) -> Vec<String> {
        line.split(' ').map(String::from).collect()
    }
    #[test]
    fn only_what_really_writes_waits() {
        for (command, line, is) in [
            ("model new", "model new box --like crate", true),
            ("model new", "model new --help", false),
            ("model list", "model list", false),
            ("upgrade", "upgrade --dry", false),
            ("recipe", "recipe hologram", false),
            ("recipe", "recipe hologram --save", true),
            ("package clean", "package clean", false),
            ("package clean", "package clean --apply", true),
        ] {
            assert_eq!(does(command, &words(line)), is, "{line}");
        }
    }
    #[test]
    fn the_human_reads_the_line_without_the_folder() {
        assert_eq!(label(words("--game C:/mine model new box --like crate")), "Run: model new box --like crate");
        assert!(label(words(&"long ".repeat(60))).ends_with(" …"));
    }
    #[test]
    fn every_command_that_waits_exists() {
        let all = tree::leaves();
        for (name, flag) in WRITES {
            let leaf = all.iter().find(|l| l.name == *name).unwrap_or_else(|| panic!("no command {name}"));
            assert!(leaf.help().contains(flag), "{name} {flag}");
        }
    }
}
