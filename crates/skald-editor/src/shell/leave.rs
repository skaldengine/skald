use super::{Shell, bar::Press, focus};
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
    pub fn enter(&mut self, win: usize) {
        let others = self.wins.iter_mut().enumerate().filter(|(i, _)| *i != win);
        others.for_each(|(_, w)| w.owes |= focus::hand_over(&w.ctx).is_some());
        if self.wins.iter().any(|w| w.owes) {
            wake::draw();
        }
    }
    pub fn owes(&self, win: usize) -> bool {
        self.wins.get(win).is_some_and(|w| w.owes)
    }
    pub fn order(&self) -> Vec<usize> {
        let mut all: Vec<_> = (0..self.wins.len()).collect();
        all.sort_by_key(|i| !self.owes(*i));
        all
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
    pub(super) fn pressed(&mut self, win: usize) {
        if self.wins[win].bar.press.take_if(|p| *p == Press::Close).is_none() {
            return;
        }
        if win == 0 {
            return self.quit();
        }
        self.may_close(win);
        self.wins[win].closing = true;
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
