mod action;
mod answer;
mod args;
mod arrange;
mod author;
mod component;
mod data;
mod files;
mod history;
mod known;
mod materials;
mod object;
mod others;
mod prefab;
mod scene;
mod screen;
mod table;
mod waiting;

pub use action::{Action, Effect, act, find, meant};
pub use answer::{Answer, Change};
pub use args::{Arg, Args, Kind};
pub use author::{Agents, Author, Fate, Review, Who};
pub use history::over;
pub use screen::READY;
pub use table::ALL;
pub use waiting::{DELETES, Leave};

use crate::Project;
use anyhow::Result;

impl Project {
    pub fn act(&mut self, name: &str, args: &Args) -> Result<Answer> {
        let action = find(ALL, name)?;
        if action.effect == Effect::Changes && !matches!(action.group(), "edit" | "file") {
            action.check(args)?;
            return self.attempt(args.yes("dry"), |p| p.carried(action, args));
        }
        action.check(args)?;
        self.carried(action, args)
    }
    fn carried(&mut self, action: &Action, args: &Args) -> Result<Answer> {
        if args.get("in").is_some() && screen::knows(action.name) {
            return screen::act(self, action.name, args);
        }
        act(ALL, self, action.name, args)
    }
}
