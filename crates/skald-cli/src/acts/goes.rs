use skald_core::files::Workspace;
use std::path::{Component, Path, PathBuf};

const HELP: [&str; 4] = ["--dry", "--dry=true", "--help", "-h"];
const NO: [&str; 3] = ["0", "false", "no"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goes {
    Writes,
    WritesWith(&'static str),
    AsksItself,
    OnlyRunning,
    Reads,
    ReadsInto(&'static [&'static str]),
    NotThisGame,
}
use Goes::*;

pub const ALL: &[(Goes, &str)] = &[
    (Writes, "assets add, effect new, import, land sketch, material new, model new, sim bake, sim plan, sound new"),
    (Writes, "scene add, scene copy, scene delete, scene format, scene move, scene prefab, scene set, scene split"),
    (Writes, "scene unpack, text export, text ids, text import, track heights, upgrade, video, voice"),
    (WritesWith("accept"), "compare"),
    (WritesWith("apply"), "package clean, place"),
    (WritesWith("save"), "recipe"),
    (WritesWith("write"), "break, perf budget"),
    (AsksItself, "build, package add, package fetch, package new, package own, package remove, package update"),
    (OnlyRunning, "bot, debug, eval, pause, press, quit, restart, resume, rewind, save, set, settings, sim, step"),
    (OnlyRunning, "replay"),
    (Reads, "ai, anim, assets list, assets search, balance, car compare, car list, change, check, describe, docs"),
    (Reads, "effect list, example, inspect, land at, land describe, land flat, land map, land section, lips"),
    (Reads, "material list, model list, net, net find, net sim, net stats, pack check, pack list, package check"),
    (Reads, "package list, package search, package show, package why, playtest, query, scene get, scene list"),
    (Reads, "sim ask, sim balance, sim bench, sim rules, sim why, sound list, state, story, test, text check"),
    (Reads, "track beside, track check, types"),
    (ReadsInto(&["out"]), "calm, film, listen, look, match, material sheet, motions, perf, shot, sound, strip"),
    (ReadsInto(&["out"]), "track show, upscale, variants"),
    (ReadsInto(&["out", "card"]), "doctor"),
    (ReadsInto(&["chart"]), "car test"),
    (ReadsInto(&["csv", "plan", "save"]), "sim run"),
    (ReadsInto(&["file"]), "replay save"),
    (ReadsInto(&["new-key"]), "net token"),
    (NotThisGame, "blender, dev, directory, edit, host, mcp, merge-file, net relay, new, play, vscode"),
];

pub fn of(command: &str) -> Option<Goes> {
    let find = |name: &str| ALL.iter().find(|g| g.1.split(", ").any(|n| n == name)).map(|g| g.0);
    find(command).or_else(|| find(command.split(' ').next()?))
}
pub fn is_listed(command: &str) -> bool {
    ALL.iter().any(|g| g.1.split(", ").any(|n| n == command))
}
pub fn may_write(command: &str) -> bool {
    matches!(of(command), Some(Writes | WritesWith(_)))
}

#[derive(Clone, Debug)]
pub struct Said {
    pub name: String,
    pub words: Vec<String>,
}
impl Said {
    pub fn new(name: impl Into<String>, words: impl IntoIterator<Item = String>) -> Self {
        Self { name: name.into(), words: words.into_iter().collect() }
    }
    fn given(&self, flag: &str) -> Option<&str> {
        let (long, short) = (format!("--{flag}"), format!("-{}", &flag[..1]));
        self.words.iter().enumerate().find_map(|(at, word)| {
            let next = || self.words.get(at + 1).map_or("", String::as_str);
            match word.strip_prefix(&long) {
                Some("") => Some(next()),
                Some(rest) => rest.strip_prefix('='),
                None if flag == "out" && !word.starts_with("--") => {
                    let rest = word.strip_prefix(&short)?;
                    Some(if rest.is_empty() { next() } else { rest.trim_start_matches('=') })
                }
                None => None,
            }
        })
    }
    fn only_looks(&self) -> bool {
        self.words.iter().any(|w| HELP.contains(&w.as_str()))
    }
    pub fn changes(&self, root: &Workspace, game: &str, at: &Path) -> bool {
        if self.only_looks() {
            return false;
        }
        match of(&self.name) {
            Some(Writes) | None => true,
            Some(WritesWith(flag)) => self.given(flag).is_some_and(|value| !NO.contains(&value)),
            Some(ReadsInto(flags)) => {
                let game = plain(&at.join(root.game(game)));
                let inside = |file: &str| {
                    let file = plain(&at.join(file));
                    file.starts_with(&game) && Workspace::is_source(&game, &file)
                };
                flags.iter().any(|flag| self.given(flag).is_some_and(inside))
            }
            Some(AsksItself | OnlyRunning | Reads | NotThisGame) => false,
        }
    }
    pub fn is_watched(&self) -> bool {
        !self.only_looks() && of(&self.name) == Some(AsksItself)
    }
}
fn plain(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut out, part| {
        match part {
            Component::ParentDir => drop(out.pop()),
            Component::CurDir => {}
            part => out.push(part),
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        acts,
        cli::tree,
        commands::{COMMANDS, Kind},
    };
    use clap::builder::ValueParser;
    use serde_json::Value;
    use skald_edit::actions::Effect;
    use std::collections::BTreeSet;

    const PARTS: [&str; 3] = ["perf budget", "replay save", "sim plan"];
    const READ_FROM: &str = "doctor --shoot, net token --keys, pack check --folder, pack list --file, sim run --from";

    fn said(line: &str) -> Said {
        let words: Vec<String> = line.split(' ').map(String::from).collect();
        let first = words.iter().take(2).cloned().collect::<Vec<_>>().join(" ");
        let known = ALL.iter().any(|g| g.1.split(", ").any(|n| n == first));
        Said::new(if known { first } else { words[0].clone() }, words)
    }
    fn changes(line: &str) -> bool {
        let at = std::env::temp_dir().join("skald_goes");
        said(line).changes(&Workspace::flat(&at), "mine", &at)
    }

    #[test]
    fn every_command_stands_in_the_table_once() {
        let listed: Vec<&str> = ALL.iter().flat_map(|g| g.1.split(", ")).collect();
        let once: BTreeSet<&str> = listed.iter().copied().collect();
        let twice: Vec<&str> = once.iter().copied().filter(|n| listed.iter().filter(|l| *l == n).count() > 1).collect();
        assert!(twice.is_empty(), "these stand twice in acts/goes.rs: {twice:?}");
        let leaves = tree::leaves();
        let mut all: BTreeSet<&str> = leaves.iter().map(|l| l.name.as_str()).collect();
        all.extend(COMMANDS.iter().map(|c| c.name));
        let without: Vec<&&str> = all.iter().filter(|n| !once.contains(**n)).collect();
        assert!(
            without.is_empty(),
            "say in acts/goes.rs whether these change the game. What does has to wait where the human wants to be \
             asked first, and it does as soon as it stands there: {without:?}"
        );
        let gone: Vec<&&str> = once.iter().filter(|n| !all.contains(**n) && !PARTS.contains(n)).collect();
        assert!(gone.is_empty(), "there are no such commands any more: {gone:?}");
    }
    #[test]
    fn every_command_that_only_reads_is_tried_or_says_why_not() {
        let all: Value = serde_json::from_str(include_str!("../../tests/commands/still.json")).unwrap();
        let run = all["run"].as_array().unwrap().iter().map(|line| said(line.as_str().unwrap()).name);
        let skipped = all["skip"].as_object().unwrap().values().flat_map(|names| names.as_str().unwrap().split(", "));
        let seen: BTreeSet<String> = run.chain(skipped.map(String::from)).collect();
        let reads = ALL.iter().filter(|g| matches!(g.0, Reads | ReadsInto(_)) || g.0 == WritesWith("accept"));
        let reads: BTreeSet<&str> = reads.flat_map(|g| g.1.split(", ")).filter(|n| *n != "replay save").collect();
        let without: Vec<&&str> = reads.iter().filter(|n| !seen.contains(**n)).collect();
        assert!(without.is_empty(), "try these in tests/commands/still.json, or say there why not: {without:?}");
        let other = |n: &&String| !reads.contains(n.as_str()) && of(n) != Some(WritesWith("save")) && *n != "break";
        assert_eq!(seen.iter().filter(other).collect::<Vec<_>>(), [""; 0], "these do not only read");
    }
    #[test]
    fn every_flag_of_the_table_exists() {
        let leaves = tree::leaves();
        for (goes, names) in ALL {
            let flags = match goes {
                WritesWith(flag) => std::slice::from_ref(flag),
                ReadsInto(flags) => flags,
                _ => continue,
            };
            for name in names.split(", ") {
                let first = name.split(' ').next().unwrap();
                let leaf = leaves.iter().find(|l| l.name == name);
                let live = || COMMANDS.iter().find(|c| c.name == first);
                for flag in flags {
                    let known = leaf.is_some_and(|l| l.help().contains(&format!("--{flag}")))
                        || live().is_some_and(|c| c.args().any(|a| a.name == *flag));
                    assert!(known, "{name} has no --{flag}");
                }
            }
        }
    }
    #[test]
    fn whatever_names_a_file_says_whether_it_writes_it() {
        let mut open = vec![];
        let is_known = |name: &str, flag: &str| {
            may_write(name)
                || matches!(of(name), Some(NotThisGame | AsksItself))
                || matches!(of(name), Some(ReadsInto(all)) if all.contains(&flag))
                || READ_FROM.split(", ").any(|r| r == format!("{name} --{flag}"))
        };
        for leaf in tree::leaves() {
            for flag in leaf.flags_of(&ValueParser::path_buf()) {
                if !is_known(&leaf.name, &flag) {
                    open.push(format!("{} --{flag}", leaf.name));
                }
            }
        }
        for c in COMMANDS {
            let outs = c.args().filter(|a| a.kind == Kind::Text && a.name == "out");
            open.extend(outs.filter(|a| !is_known(c.name, a.name)).map(|a| format!("{} --{}", c.name, a.name)));
        }
        assert!(open.is_empty(), "say in acts/goes.rs whether these files are written: {open:?}");
    }
    #[test]
    fn what_changes_the_game_goes_through_the_table_of_actions_or_through_the_gate() {
        let shown = acts::all().filter(|a| acts::is_shown(a.name) && a.effect == Effect::Changes).map(|a| a.name);
        assert_eq!(shown.collect::<BTreeSet<_>>(), BTreeSet::from(["editor.discard", "editor.keep"]));
        let runs = acts::all().filter(|a| a.effect == Effect::Runs && !acts::is_shown(a.name)).map(|a| a.group());
        assert_eq!(runs.collect::<BTreeSet<_>>(), BTreeSet::from(["edit", "git"]));
    }
    #[test]
    fn only_what_really_writes_waits() {
        for (line, is) in [
            ("model new box --like crate", true),
            ("model new --help", false),
            ("model list", false),
            ("video intro.mp4", true),
            ("upgrade --dry", false),
            ("scene set lamp light.power 12", true),
            ("recipe hologram", false),
            ("recipe hologram --save", true),
            ("package clean", false),
            ("package clean --apply", true),
            ("place lantern --near hero", false),
            ("place lantern --near hero --apply 1", true),
            ("place lantern --apply=1", true),
            ("perf budget", false),
            ("perf budget --write", true),
            ("perf budget --write=false", false),
            ("break barrel --write", true),
            ("set env.fog 0.01", false),
            ("shot", false),
            ("shot -o out.png", false),
            ("shot -o games/mine/textures/wall_color.png", true),
            ("shot --out=games/mine/cache/a.png", false),
            ("look --at boss --out games/other/../mine/a.png", true),
            ("replay save --file=games/mine/bots/run.json", true),
            ("replay load --file=games/mine/bots/run.json", false),
            ("a new command", true),
        ] {
            assert_eq!(changes(line), is, "{line}");
        }
    }
}
