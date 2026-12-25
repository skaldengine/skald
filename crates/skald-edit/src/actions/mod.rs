mod action;
mod answer;
mod args;
mod history;
mod known;
mod table;

pub use action::{Action, Effect, act, find};
pub use answer::{Answer, Change};
pub use args::{Arg, Args, Kind};
pub use table::ALL;

use crate::Project;
use anyhow::Result;

impl Project {
    pub fn act(&mut self, name: &str, args: &Args) -> Result<Answer> {
        act(ALL, self, name, args)
    }
}
