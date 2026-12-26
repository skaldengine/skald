use super::{Shell, focus};
use crate::wake;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(1);

impl Shell {
    pub fn quit(&mut self) {
        self.wins.iter_mut().for_each(|w| w.owes |= focus::hand_over(&w.ctx).is_some());
        if self.wins.iter().any(|w| w.owes) {
            self.leaving = Some(Instant::now());
            wake::draw();
        } else {
            self.ed.leave();
        }
    }
    pub fn may_close(&mut self, win: usize) -> bool {
        let Some(w) = self.wins.get_mut(win) else { return true };
        w.owes |= focus::hand_over(&w.ctx).is_some();
        w.closing = w.owes;
        if w.closing {
            wake::draw();
        }
        !w.closing
    }
    pub fn closing(&self) -> Option<usize> {
        self.wins.iter().position(|w| w.closing && !w.owes)
    }
    pub(super) fn handed_over(&mut self, win: usize) {
        self.wins[win].owes = false;
        let Some(since) = self.leaving else { return };
        if self.wins.iter().all(|w| !w.owes) || since.elapsed() > PATIENCE {
            self.leaving = None;
            self.ed.leave();
        }
        wake::draw();
    }
}
