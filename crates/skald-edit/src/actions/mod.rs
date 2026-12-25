mod action;
mod answer;
mod args;
mod author;
mod files;
mod history;
mod known;
mod materials;
mod table;

pub use action::{Action, Effect, act, find, meant};
pub use answer::{Answer, Change};
pub use args::{Arg, Args, Kind};
pub use author::{Agents, Author, Fate, Review, Who};
pub use table::ALL;

use crate::Project;
use anyhow::Result;

impl Project {
    pub fn act(&mut self, name: &str, args: &Args) -> Result<Answer> {
        act(ALL, self, name, args)
    }
}
