use crate::engine::Engine;
use skald_editor::Editor;
use skald_render::PRESETS;
use std::time::{Duration, Instant};

const SETTLE: u32 = 40;
const STAYS: u32 = 4;
const SPARE: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Views {
    busy: u32,
    own: [u32; 2],
    keys: [Option<u64>; 2],
    drawn: [Option<Instant>; 2],
    stays: (bool, u32),
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Turn {
    pub scene: bool,
    pub game: bool,
    pub goes: bool,
}

pub fn is_weak(e: &Engine) -> bool {
    e.a.desk.settings.base() == PRESETS[0] || e.gpu.limits.is_small()
}

impl Views {
    pub fn stir(&mut self, frames: u32) {
        self.busy = self.busy.max(frames);
    }
    pub fn left(&self) -> u32 {
        self.own.into_iter().fold(self.busy, u32::max)
    }
    pub fn keys(&self) -> [Option<u64>; 2] {
        self.keys
    }
    pub fn turn(&mut self, ed: &Editor, picking: bool, weak: bool) -> Turn {
        if ed.look.pick.is_some() {
            self.own[0] = SETTLE;
        }
        let goes = ed.breathes() || ed.play.runs();
        let front = ed.play.on() && ed.play.screen.front;
        self.step(ed.view_keys(), goes, [picking, false], weak.then_some(front as usize))
    }
    pub fn owe(&mut self, view: usize) {
        (self.own[view], self.drawn[view]) = (self.own[view].max(1), None);
    }
    pub fn stays(&mut self, plays: bool, beside: bool) -> bool {
        let same = self.stays.0 == plays && beside;
        self.stays = (plays, if same { self.stays.1.saturating_add(1) } else { 0 });
        self.stays.1 >= STAYS
    }
    fn step(&mut self, keys: [Option<u64>; 2], goes: bool, asked: [bool; 2], front: Option<usize>) -> Turn {
        let goes = goes || self.busy > 0;
        let both = keys.iter().all(|k| k.is_some());
        let now = Instant::now();
        let draw = [0, 1].map(|k| {
            if self.keys[k] != keys[k] {
                (self.keys[k], self.own[k]) = (keys[k], SETTLE);
            }
            if keys[k].is_none() {
                (self.own[k], self.drawn[k]) = (0, None);
                return false;
            }
            if !goes && self.own[k] == 0 && !asked[k] {
                return false;
            }
            let spares = both && front.is_some_and(|f| f != k);
            if spares && self.drawn[k].is_some_and(|t| now - t < SPARE) {
                self.own[k] = self.own[k].max(1);
                return false;
            }
            (self.own[k], self.drawn[k]) = (self.own[k].saturating_sub(1), Some(now));
            true
        });
        self.busy = self.busy.saturating_sub(1);
        Turn { scene: draw[0], game: draw[1], goes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: [Option<u64>; 2] = [Some(1), Some(1)];
    const NONE: [bool; 2] = [false; 2];

    fn calm(keys: [Option<u64>; 2]) -> Views {
        let mut v = Views::default();
        while v.step(keys, false, NONE, None) != Turn::default() {}
        v
    }
    #[test]
    fn at_rest_nothing_is_drawn() {
        let mut v = calm(BOTH);
        assert_eq!((v.left(), v.step(BOTH, false, NONE, None)), (0, Turn::default()));
    }
    #[test]
    fn a_camera_moves_only_its_own_view() {
        let mut v = calm(BOTH);
        let t = v.step([Some(2), Some(1)], false, NONE, None);
        assert_eq!(t, Turn { scene: true, game: false, goes: false });
        v.stir(1);
        assert_eq!(v.step([Some(2), Some(1)], false, NONE, None), Turn { scene: true, game: true, goes: true });
    }
    #[test]
    fn a_hidden_view_costs_nothing_and_comes_back_fresh() {
        let mut v = calm(BOTH);
        assert_eq!(v.step([None, Some(1)], true, NONE, None), Turn { scene: false, game: true, goes: true });
        assert!(v.step(BOTH, false, NONE, None).scene);
    }
    #[test]
    fn a_view_that_is_about_to_go_is_not_prepared() {
        let mut v = Views::default();
        assert_eq!([true; 5].map(|_| v.stays(true, true)), [false, false, false, false, true]);
        assert!(!v.stays(false, true) && !v.stays(false, false));
    }
    #[test]
    fn on_a_weak_computer_the_view_behind_gets_two_pictures_a_second_and_the_last_one_too() {
        let mut v = calm(BOTH);
        v.stir(1);
        assert_eq!(v.step(BOTH, false, NONE, Some(1)), Turn { scene: false, game: true, goes: true });
        assert_eq!((v.left(), v.step(BOTH, false, NONE, Some(1))), (1, Turn::default()));
        v.drawn[0] = None;
        assert_eq!(v.step(BOTH, false, NONE, Some(1)), Turn { scene: true, game: false, goes: false });
        assert_eq!(v.left(), 0);
    }
}
