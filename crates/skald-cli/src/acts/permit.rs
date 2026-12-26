use super::{large::agents, voice};
use crate::dev;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_edit::actions::{Args, Change, Who};
use skald_editor::review::{ASKED, Errand};

pub const NAME: &str = "permit";

#[derive(Default, Serialize, Deserialize)]
pub struct Wish {
    pub label: String,
    pub about: Vec<String>,
    pub changed: Vec<Change>,
    pub warnings: Vec<String>,
    pub errand: Errand,
}

pub fn is_needed(root: &Workspace, game: &str) -> bool {
    std::env::var_os(ASKED).is_none()
        && voice::author().kind == Who::Agent
        && agents().asks_outside()
        && dev::edits(root, game)
}
pub fn ask(root: &Workspace, wish: Wish, more: &[&str]) -> Result<Option<Value>> {
    let words = voice::words().into_iter().skip(1).map(|w| w.to_string_lossy().into_owned());
    let words = words.chain(more.iter().map(|w| w.to_string())).collect();
    let errand = Errand { words, at: std::env::current_dir()? };
    send(root, Wish { errand, ..wish })
}
pub(super) fn send(root: &Workspace, wish: Wish) -> Result<Option<Value>> {
    let answer = dev::ask(root, NAME, Args::from(json!(wish)).0)?;
    Ok(Some(answer).filter(|a| a["review"] == "waiting"))
}
