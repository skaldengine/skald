use super::{super::again, App};
use crate::{alert, crash};
use anyhow::Result;
use std::time::Duration;

const STEADY: Duration = Duration::from_secs(60);

impl App {
    pub fn end(mut self) -> Result<()> {
        let result = std::mem::replace(&mut self.result, Ok(()));
        let game = self.desk.as_ref().and(self.project.as_ref()).map(|(root, game)| root.game(game));
        let (steady, words) = (self.born.elapsed() > STEADY, self.words());
        drop(self);
        let Some(game) = game.filter(|_| result.as_ref().is_err_and(crash::lost_card)) else { return result };
        let Err(e) = result else { return Ok(()) };
        let help = crash::failed(&e);
        if help.is_none() && !steady {
            return Err(e);
        }
        log::error!("{e:#}");
        let text = format!(
            "The graphics card stopped working. The editor opens again after this message and offers what was not \
             saved.\n\n{}",
            help.unwrap_or_else(|| format!("{e:#}"))
        );
        alert::show("The editor starts again", &crash::full(&text));
        again::start(Some(game), &words)
    }
    pub(super) fn words(&self) -> Vec<&'static str> {
        [("--mute", self.o.mute), ("--validate", self.validate)].iter().filter(|w| w.1).map(|w| w.0).collect()
    }
}
