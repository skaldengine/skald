use super::{
    goes::Said,
    large::agents,
    line::Line,
    permit::{self, Wish},
    voice,
    witness::Witness,
};
use crate::{cli::tree, client, commands, dev, place::Place};
use anyhow::{Result, ensure};
use serde_json::Value;
use skald_core::files::Workspace;
use skald_edit::actions::{Review, Who};
use skald_editor::review::{ASKED, Errand};

const LONGEST: usize = 90;
const WATCH: &str = "--watch";

enum Way {
    Waits(Value),
    Goes(Option<Witness>),
}

pub fn on_the_line(here: &Place, command: String) -> Result<Option<Option<Witness>>> {
    let Ok(game) = here.game() else { return Ok(Some(None)) };
    let words: Vec<String> = voice::words().into_iter().skip(1).map(|w| w.to_string_lossy().into_owned()).collect();
    Ok(match begin(&here.root, game, &Said::new(command, words.clone()), words)? {
        Way::Goes(witness) => Some(witness),
        Way::Waits(answer) => {
            client::say(&answer);
            None
        }
    })
}
fn begin(root: &Workspace, game: &str, said: &Said, line: Vec<String>) -> Result<Way> {
    let at = std::env::current_dir()?;
    let changes = said.changes(root, game, &at);
    if !(changes || said.is_watched()) || voice::author().kind != Who::Agent || !dev::edits(root, game) {
        return Ok(Way::Goes(None));
    }
    let stays = line.iter().any(|w| w == WATCH);
    let label = label(line.clone());
    let accepted = std::env::var_os(ASKED).is_some();
    if changes && !accepted && agents().review == Review::Ask {
        ensure!(!stays, "the human looks at every change first, and {WATCH} would go on changing. Leave it out");
        let errand = Errand { at, words: line };
        let wish = Wish { label: label.clone(), about: vec![about(&said.name)], errand, ..Wish::default() };
        if let Some(answer) = permit::send(root, wish)? {
            return Ok(Way::Waits(answer));
        }
    }
    let signs_itself = said.name.starts_with("scene ");
    let witness = (!stays && !signs_itself).then(|| Witness::begin(root, game, label, accepted)).transpose()?;
    Ok(Way::Goes(witness))
}
pub fn around(root: &Workspace, game: &str, said: &Said, work: impl FnOnce() -> Result<Value>) -> Result<Value> {
    let named = ["--game".into(), root.game(game).display().to_string()];
    let witness = match begin(root, game, said, named.into_iter().chain(said.words.iter().cloned()).collect())? {
        Way::Waits(answer) => return Ok(answer),
        Way::Goes(witness) => witness,
    };
    let done = work();
    let told = witness.and_then(|w| w.end().inspect_err(|e| log::warn!("{e:#}")).ok());
    let mut answer = done?;
    if let (Some(Value::Object(told)), Some(answer)) = (told, answer.as_object_mut()) {
        told.into_iter().for_each(|(key, value)| drop(answer.entry(key).or_insert(value)));
    }
    Ok(answer)
}
fn about(command: &str) -> String {
    let leaf = tree::leaves().into_iter().find(|l| l.name == command).map(|l| l.about);
    let live = || commands::find(command.split(' ').next()?).map(|c| c.help.to_string());
    leaf.or_else(live).unwrap_or_default()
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
    #[test]
    fn the_human_reads_the_line_without_the_folder() {
        let words = |line: &str| line.split(' ').map(String::from).collect();
        assert_eq!(label(words("--game C:/mine model new box --like crate")), "Run: model new box --like crate");
        assert!(label(words(&"long ".repeat(60))).ends_with(" …"));
    }
    #[test]
    fn the_human_reads_what_a_command_does() {
        assert!(about("model new").contains("Write one of them into the game"));
        assert!(about("place").contains("--apply 1 writes") && about("perf budget").len() > 20);
    }
}
