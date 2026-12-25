mod mail;
#[cfg(test)]
mod tests;
mod track;

pub use track::{Beat, TALK, Track};

use std::collections::VecDeque;

pub const DEEP: u32 = 60;

pub struct Roll {
    pub me: Option<usize>,
    pub host: bool,
    pub window: u32,
    pub tracks: Vec<Track>,
    pub tick: u32,
    own: VecDeque<Beat>,
    used: VecDeque<(u32, Vec<Beat>)>,
    wrong: Option<u32>,
    talk: VecDeque<Vec<u8>>,
    away: Vec<bool>,
    peers: Vec<Option<mail::Peer>>,
    pub(crate) pulse: mail::Pulse,
    pub late: u32,
}
impl Roll {
    pub fn new(seats: usize, me: Option<usize>, host: bool, window: u32) -> Self {
        let away = (0..seats).map(|k| Some(k) != me).collect();
        Self {
            me,
            host,
            window,
            tracks: vec![Track::default(); seats],
            tick: 0,
            own: VecDeque::new(),
            used: VecDeque::new(),
            wrong: None,
            talk: VecDeque::new(),
            away,
            peers: (0..seats).map(|_| None).collect(),
            pulse: mail::Pulse::default(),
            late: 0,
        }
    }
    pub fn sure(&self) -> u32 {
        self.tracks.iter().map(|t| t.have).min().unwrap_or(0)
    }
    pub fn firm(&self, t: u32) -> bool {
        let one = |(k, tr): (usize, &Track)| tr.have > t || self.host && (self.away[k] || Some(k) == self.me);
        self.tracks.iter().enumerate().all(one)
    }
    pub fn may_step(&self) -> bool {
        self.tick < self.sure() + DEEP - 4
    }
    pub fn say(&mut self, data: Vec<u8>) -> bool {
        let ok = data.len() <= TALK && self.talk.len() < 64;
        if ok {
            self.talk.push_back(data);
        }
        ok
    }
    pub fn press(&mut self, mut b: Beat, delay: u32) {
        let Some(me) = self.me else { return };
        b.press = crate::share::Press { n: 0, dt: 1, seen: 0, ..b.press };
        let goal = self.tick + delay;
        while self.tracks[me].have + self.own.len() as u32 <= goal {
            let mut b = if self.tracks[me].have + self.own.len() as u32 == goal { b.clone() } else { b.held() };
            b.talk = self.talk.pop_front().unwrap_or_default();
            if self.host { self.tracks[me].push(b) } else { self.own.push_back(b) }
        }
    }
    pub fn beats(&self, t: u32) -> Vec<Beat> {
        let one = |(k, tr): (usize, &Track)| match t.checked_sub(tr.have) {
            Some(d) if Some(k) == self.me && !self.own.is_empty() => {
                self.own.get(d as usize).cloned().unwrap_or_else(|| self.own[self.own.len() - 1].held())
            }
            _ => tr.at(t),
        };
        self.tracks.iter().enumerate().map(one).collect()
    }
    pub fn step(&mut self, t: u32) -> Vec<Beat> {
        let b = self.beats(t);
        while self.used.back().is_some_and(|u| u.0 >= t) {
            self.used.pop_back();
        }
        self.used.push_back((t, b.clone()));
        while self.used.len() > DEEP as usize {
            self.used.pop_front();
        }
        self.tick = self.tick.max(t + 1);
        b
    }
    pub fn wrong(&mut self) -> Option<u32> {
        self.wrong.take()
    }
    pub fn doubt(&self) -> Option<u32> {
        self.wrong
    }
    pub fn decide(&mut self) {
        if !self.host {
            return;
        }
        let me = self.me;
        for k in (0..self.tracks.len()).filter(|k| Some(*k) != me) {
            let due = if self.away[k] { self.tick } else { self.tick.saturating_sub(self.window) };
            while self.tracks[k].have < due {
                let b = self.tracks[k].at(self.tracks[k].have);
                self.late += !self.away[k] as u32;
                self.fix(k, b);
            }
        }
    }
    fn fix(&mut self, k: usize, b: Beat) {
        let t = self.tracks[k].have;
        let used = self.used.iter().find(|u| u.0 == t);
        if used.is_some_and(|u| u.1[k] != b) {
            self.wrong = Some(self.wrong.map_or(t, |w| w.min(t)));
        }
        if Some(k) == self.me
            && let Some(mine) = self.own.pop_front()
            && !mine.talk.is_empty()
            && b.talk != mine.talk
        {
            self.talk.push_front(mine.talk);
        }
        self.tracks[k].push(b);
    }
    pub fn seat(&mut self, k: usize, here: bool, talk: &[u8]) {
        self.away[k] = !here;
        if self.host && Some(k) != self.me {
            self.fix(k, Beat { here, press: track::blank().press, talk: talk.to_vec() });
            self.peers[k] = here.then(mail::Peer::default);
        }
    }
    pub fn quiet(&mut self, k: usize) {
        if self.host && Some(k) != self.me && !self.away[k] {
            (self.away[k], self.peers[k]) = (true, None);
            self.fix(k, Beat { here: true, ..track::blank() });
        }
    }
    pub fn back(&mut self, k: usize) {
        (self.away[k], self.peers[k]) = (false, Some(mail::Peer::default()));
    }
    pub fn is_away(&self, k: usize) -> bool {
        self.away[k]
    }
    pub fn lead(&mut self) {
        self.host = true;
        if let Some(me) = self.me {
            while let Some(b) = self.own.pop_front() {
                self.tracks[me].push(b);
            }
            self.away[me] = false;
        }
        let me = self.me;
        for k in (0..self.tracks.len()).filter(|k| Some(*k) != me) {
            let here = self.tracks[k].have.checked_sub(1).is_some_and(|t| self.tracks[k].at(t).here);
            self.away[k] = true;
            if here {
                self.fix(k, track::blank());
            }
        }
    }
}
