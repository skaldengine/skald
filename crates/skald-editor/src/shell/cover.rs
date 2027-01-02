use super::{
    Shell,
    dock::{self, place},
};
use std::mem::replace;

const OWN: &str = "inspector";
const GAME: &str = "game";

#[derive(Default)]
pub struct Cover {
    by: Option<String>,
    seen: u64,
    behind: Option<String>,
}

impl Shell {
    pub(super) fn bring(&mut self, id: &str) {
        let had = self.shows(OWN) || self.cover.by.is_some();
        self.wins.iter_mut().for_each(|w| drop(w.full.take_if(|f| *f != id)));
        if !self.wins.iter_mut().any(|w| dock::focus(&mut w.tree, id)) {
            dock::open(&mut self.wins[0].tree, dock::Pane::new(id));
        }
        self.cover.by = (had && !self.shows(OWN)).then(|| id.into());
    }
    pub(super) fn uncover(&mut self, chosen: bool) {
        let now = self.ed.select.revision();
        let is_new = replace(&mut self.cover.seen, now) != now;
        if chosen {
            self.cover.by = None;
        }
        let Some(by) = self.cover.by.as_deref().filter(|_| is_new && !self.ed.select.is_empty()) else { return };
        let inside = self.wins.iter().any(|w| w.under.as_deref() == Some(by));
        if !inside && !(by == "material" && self.ed.material.is_free) {
            self.bring(OWN);
        }
    }
    pub(super) fn show_game(&mut self) {
        self.cover.behind = self.wins.iter().find_map(|w| place::in_front(&w.tree, GAME));
        self.bring(GAME);
    }
    pub(super) fn leave_game(&mut self) {
        let back = self.cover.behind.take().filter(|id| self.holder(id).is_some());
        if self.sees(GAME) {
            self.bring(back.as_deref().unwrap_or("viewport"));
        }
    }
    fn sees(&self, id: &str) -> bool {
        self.wins.iter().any(|w| w.full.as_ref().map_or_else(|| dock::shows(&w.tree, id), |full| full == id))
    }
    fn shows(&self, id: &str) -> bool {
        self.wins.iter().any(|w| dock::shows(&w.tree, id))
    }
}
