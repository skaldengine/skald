use super::Cli;
use crate::tools;
use clap::{ArgMatches, Command, CommandFactory};

pub struct Leaf {
    pub name: String,
    pub about: String,
    command: Command,
}
impl Leaf {
    pub fn help(&self) -> String {
        self.command.clone().render_long_help().to_string()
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
