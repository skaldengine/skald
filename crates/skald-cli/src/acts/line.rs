use super::{GROUPS, all, call, help, in_group, voice, words};
use crate::{boot, client, place::Place};
use anyhow::{Result, anyhow};
use serde_json::Value;
use skald_edit::actions::{Action, Kind, meant};

const SHARED: [&str; 2] = ["edit", "land"];

pub struct Line {
    pub game: Option<String>,
    pub words: Vec<String>,
}
impl Line {
    pub fn read(all: impl IntoIterator<Item = String>) -> Self {
        let mut line = Self { game: None, words: vec![] };
        let mut all = all.into_iter();
        while let Some(word) = all.next() {
            match word.strip_prefix("--game") {
                Some("") => line.game = all.next(),
                Some(rest) if rest.starts_with('=') => line.game = Some(rest[1..].into()),
                _ if word == "--validate" && line.words.is_empty() => {}
                _ => line.words.push(word),
            }
        }
        line
    }
    pub fn is_ours(&self, is_scene: impl Fn(&str) -> bool) -> bool {
        let known = |group: &str, name: &String| in_group(group).any(|a| a.name[group.len() + 1..] == **name);
        match &self.words[..] {
            [group, name, rest @ ..] if group == "scene" => {
                let Some(action) = in_group(group).find(|a| a.name[group.len() + 1..] == **name) else {
                    return name == "rename";
                };
                if action.name == "scene.new" {
                    return true;
                }
                let loose = loose(action, rest);
                loose.len() == 1 && is_scene(loose[0])
            }
            [group, name, ..] if SHARED.contains(&group.as_str()) => known(group, name),
            [group, ..] => !SHARED.contains(&group.as_str()) && group != "scene" && GROUPS.contains(&group.as_str()),
            [] => false,
        }
    }
    pub fn asks_for_help(&self) -> bool {
        self.words.len() == 1 || self.words[1..].iter().any(|w| w == "--help" || w == "-h")
    }
    pub fn help(&self) -> Result<String> {
        match self.words.get(1).filter(|w| !w.starts_with('-') && *w != "help") {
            Some(_) => Ok(help::action(self.action()?)),
            None => Ok(help::group(&self.words[0])),
        }
    }
    pub fn action(&self) -> Result<&'static Action> {
        let (group, name) = (&self.words[0], &self.words[1]);
        let short = |a: &'static Action| &a.name[group.len() + 1..];
        in_group(group).find(|a| short(a) == name).ok_or_else(|| {
            let near = meant(&format!("{group}.{name}"), all().map(|a| a.name));
            let near = near.map(|n| format!(", did you mean '{}'?", help::spoken(n))).unwrap_or(".".into());
            anyhow!("there is no command 'skald {group} {name}'{near} 'skald {group}' lists all of them")
        })
    }
}
fn loose<'a>(action: &Action, words: &'a [String]) -> Vec<&'a str> {
    let takes_a_value = |flag: &str| action.all_args().any(|a| a.name == flag && a.kind != Kind::YesNo);
    let (mut out, mut words) = (vec![], words.iter());
    while let Some(word) = words.next() {
        match word.strip_prefix("--") {
            Some(flag) if takes_a_value(flag) => drop(words.next()),
            Some(_) => {}
            None => out.push(word.as_str()),
        }
    }
    out
}
pub fn run() -> Option<Result<()>> {
    let line = Line::read(voice::words().into_iter().skip(1).map(|w| w.to_string_lossy().into_owned()));
    if !line.is_ours(|name| place(&line).is_ok_and(|p| has_scene(&p, name))) {
        return None;
    }
    Some(work(&line))
}
fn place(line: &Line) -> Result<Place> {
    Place::find(boot::home()?, &std::env::current_dir()?, line.game.as_deref())
}
fn has_scene(place: &Place, name: &str) -> bool {
    place.game().is_ok_and(|g| place.root.game(g).join(format!("scenes/{name}.toml")).is_file())
}
fn work(line: &Line) -> Result<()> {
    if line.asks_for_help() {
        print!("{}", line.help()?);
        return Ok(());
    }
    let action = line.action()?;
    let args = words::read(action, &line.words[2..]).map_err(|e| anyhow!("{e}\nUsage: {}", help::usage(action)))?;
    let place = place(line)?;
    match call(&place.root, place.game()?, action.name, args)? {
        Value::String(text) => println!("{text}"),
        answer => client::say(&answer),
    }
    Ok(())
}
