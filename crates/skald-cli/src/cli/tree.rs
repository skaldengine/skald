use super::Cli;
use crate::tools;
use anyhow::{Result, bail};
use clap::{Arg, ArgMatches, Command, CommandFactory};
use serde_json::{Map, Value};

const USAGE: &str = "All of its values: skald help ";

pub struct Leaf {
    pub name: String,
    pub about: String,
    command: Command,
}
impl Leaf {
    pub fn help(&self) -> String {
        self.command.clone().render_long_help().to_string()
    }
    pub fn line(&self, given: &Map<String, Value>) -> Result<Vec<String>> {
        let known = |key: &String| self.command.get_arguments().any(|a| a.get_id().as_str() == key);
        if let Some(key) = given.keys().find(|key| *key != "do" && !known(key)) {
            bail!("'{key}' does not belong to {}. {USAGE}{}", self.name, self.name);
        }
        let mut words: Vec<String> = self.name.split(' ').map(String::from).collect();
        let is_given = |a: &&Arg| given.get(a.get_id().as_str()).is_some_and(|v| *v != Value::Bool(false));
        let (loose, named): (Vec<&Arg>, Vec<&Arg>) =
            self.command.get_arguments().filter(is_given).partition(|a| a.is_positional());
        let spoken = |a: &Arg| match &given[a.get_id().as_str()] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        for a in named {
            let flag = a.get_long().unwrap_or_default();
            words.push(match a.get_action().takes_values() {
                true => format!("--{flag}={}", spoken(a)),
                false => format!("--{flag}"),
            });
        }
        words.extend(loose.into_iter().map(spoken));
        let line = ["skald".to_string()].into_iter().chain(words.iter().cloned());
        if let Err(e) = Cli::command().try_get_matches_from(line) {
            let why = e.to_string();
            let why = why.split("\n\nUsage").next().unwrap_or_default();
            bail!("{}. {USAGE}{}", why.trim_start_matches("error: ").trim(), self.name);
        }
        Ok(words)
    }
    #[cfg(test)]
    pub fn flags_of(&self, kind: &clap::builder::ValueParser) -> Vec<String> {
        let all = self.command.get_arguments().filter(|a| a.get_value_parser().type_id() == kind.type_id());
        all.map(|a| a.get_long().map_or_else(|| a.get_id().to_string(), String::from)).collect()
    }
}
pub fn leaves() -> Vec<Leaf> {
    let mut all = Cli::command();
    all.build();
    let mut sound = tools::sound::command();
    sound.build();
    below(&all).chain([&sound]).flat_map(leaves_of).collect()
}
fn below(all: &Command) -> impl Iterator<Item = &Command> {
    all.get_subcommands().filter(|c| !c.is_hide_set() && c.get_name() != "help")
}
fn leaves_of(all: &Command) -> Vec<Leaf> {
    let top = all.get_name().rsplit(' ').next().unwrap_or_default();
    let one = |name: String, c: &Command| {
        let about = c.get_about().or(all.get_about()).map(|t| t.to_string()).unwrap_or_default();
        Leaf { name, about, command: c.clone() }
    };
    if below(all).next().is_none() {
        return vec![one(top.into(), all)];
    }
    below(all).map(|c| one(format!("{top} {}", c.get_name()), c)).collect()
}
pub fn said(found: &ArgMatches) -> String {
    let Some((name, more)) = found.subcommand() else { return String::new() };
    let word = match more.try_get_raw("") {
        Ok(Some(words)) => words.map(|w| w.to_string_lossy().into_owned()).next(),
        _ => more.subcommand_name().map(String::from),
    };
    [Some(name.to_string()), word].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

#[test]
fn a_line_says_which_command_it_is() {
    let of = |line: &str| said(&Cli::command().try_get_matches_from(line.split(' ')).unwrap());
    for (line, name) in [
        ("skald --game x material new wall --like brick", "material new"),
        ("skald sound new step --like steps", "sound new"),
        ("skald import chair.glb", "import"),
        ("skald look --at boss", "look --at"),
        ("skald recipe hologram --save", "recipe"),
    ] {
        assert_eq!(of(line), name, "{line}");
    }
    let all = leaves();
    let help = |name: &str| all.iter().find(|l| l.name == name).unwrap().help();
    assert!(help("material new").contains("--like") && help("sound new").contains("--seed"));
    assert!(all.iter().all(|l| !l.about.is_empty()));
}

#[test]
fn values_over_mcp_become_the_same_line() {
    let all = leaves();
    let line = |name: &str, given: Value| {
        let leaf = all.iter().find(|l| l.name == name).unwrap();
        leaf.line(given.as_object().unwrap()).map(|words| words.join(" "))
    };
    use serde_json::json;
    let lamp = json!({"do": "set", "thing": "lamp", "key": "light.power", "value": -12, "scene": "start"});
    assert_eq!(line("scene set", lamp).unwrap(), "scene set --scene=start lamp light.power -12");
    let gone = json!({"do": "set", "thing": "lamp", "key": "light", "value": null, "dry": true});
    assert_eq!(line("scene set", gone).unwrap(), "scene set --dry lamp light null");
    let land = json!({"do": "sketch", "sentence": "river from the north", "size": 900, "replace": false});
    assert_eq!(line("land sketch", land).unwrap(), "land sketch --size=900 river from the north");
    assert!(line("scene set", json!({"thing": "lamp"})).unwrap_err().to_string().contains("skald help scene set"));
    assert!(line("scene delete", json!({"thing": "a", "speed": 3})).unwrap_err().to_string().contains("'speed'"));
}

#[cfg(test)]
fn doubled(c: &Command, above: &[&clap::Arg], at: &str) -> Vec<String> {
    let at = format!("{at} {}", c.get_name());
    let hides = |a: &clap::Arg| above.iter().any(|g| g.get_id() == a.get_id() || g.get_long() == a.get_long());
    let own = c.get_arguments().filter(|a| a.get_long().is_some() && hides(a));
    let mut out: Vec<String> = own.map(|a| format!("{at} --{}", a.get_long().unwrap_or_default())).collect();
    let all: Vec<&clap::Arg> = above.iter().copied().chain(c.get_arguments().filter(|a| a.is_global_set())).collect();
    out.extend(c.get_subcommands().flat_map(|c| doubled(c, &all, &at)));
    out
}
#[test]
fn no_command_takes_a_name_that_every_command_has() {
    assert_eq!(doubled(&Cli::command(), &[], "").join("\n"), "");
}
