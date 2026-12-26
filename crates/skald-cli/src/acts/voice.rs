use serde_json::Value;
use skald_edit::actions::Author;
use std::{ffi::OsString, io::IsTerminal, sync::RwLock};

static NAME: RwLock<Option<String>> = RwLock::new(None);

pub fn author() -> Author {
    let given = NAME.read().unwrap_or_else(|e| e.into_inner()).clone();
    let given = given.or_else(from_outside);
    let hand = std::io::stdin().is_terminal() || std::io::stdout().is_terminal();
    of(given.as_deref(), hand)
}
pub fn words() -> Vec<OsString> {
    let (words, name) = split(std::env::args_os());
    if name.is_some() {
        call_it(name);
    }
    words
}
pub fn greeted(params: &Value) {
    if NAME.read().is_ok_and(|n| n.is_none()) && from_outside().is_none() {
        call_it(Some(introduced(params)));
    }
}
fn call_it(name: Option<String>) {
    *NAME.write().unwrap_or_else(|e| e.into_inner()) = name;
}
fn from_outside() -> Option<String> {
    std::env::var("SKALD_AGENT").ok().filter(|n| !n.trim().is_empty())
}
fn of(given: Option<&str>, hand: bool) -> Author {
    match given {
        Some(name) => Author::agent(name),
        None if hand => Author::human(),
        None => Author::agent(""),
    }
}
fn introduced(params: &Value) -> String {
    let info = &params["clientInfo"];
    let name = ["title", "name"].iter().find_map(|k| info[k].as_str().filter(|n| !n.trim().is_empty()));
    name.unwrap_or_default().into()
}
fn split(all: impl IntoIterator<Item = OsString>) -> (Vec<OsString>, Option<String>) {
    let (mut words, mut name) = (vec![], None);
    let mut all = all.into_iter();
    while let Some(word) = all.next() {
        match word.to_str().and_then(|w| w.strip_prefix("--as")) {
            Some("") => match all.next() {
                Some(next) => name = Some(next.to_string_lossy().into_owned()),
                None => words.push(word),
            },
            Some(rest) if rest.starts_with('=') => name = Some(rest[1..].into()),
            _ => words.push(word),
        }
    }
    (words, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_name_is_taken_out_of_the_line() {
        let read = |line: &str| {
            let (words, name) = split(line.split(' ').map(OsString::from));
            (words.iter().map(|w| w.to_str().unwrap()).collect::<Vec<_>>().join(" "), name)
        };
        let line = "object set lamp pos 1;2;3";
        assert_eq!(read(line), (line.into(), None));
        for named in ["--as Claude object set lamp pos 1;2;3", "object set lamp --as=Claude pos 1;2;3"] {
            assert_eq!(read(named), (line.into(), Some("Claude".into())), "{named}");
        }
        assert_eq!(read("look --as"), ("look --as".into(), None));
        assert_eq!(read("look --assets"), ("look --assets".into(), None));
    }
    #[test]
    fn whoever_types_is_a_human_and_everybody_else_an_agent() {
        assert_eq!(of(None, true), Author::human());
        assert_eq!(of(None, false), Author::agent(""));
        assert_eq!(of(Some("Claude"), true), Author::agent("Claude"));
    }
    #[test]
    fn an_agent_introduces_itself_over_mcp() {
        let hello = json!({"clientInfo": {"name": "claude-code", "version": "2"}});
        assert_eq!(introduced(&hello), "claude-code");
        let title = json!({"clientInfo": {"name": "claude-code", "title": "Claude Code"}});
        assert_eq!(introduced(&title), "Claude Code");
        assert_eq!(introduced(&json!({})), "");
    }
}
