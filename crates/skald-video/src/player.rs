use crate::Film;
use skald_work::{Desk, alone};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

const AHEAD: usize = 20;
const MOST: usize = 160 << 20;
const LEAST: usize = 4;

#[derive(Default)]
struct Ready {
    now: usize,
    over: bool,
    done: BTreeMap<usize, Vec<u8>>,
    spare: Vec<Vec<u8>>,
    fault: Option<String>,
}
impl Ready {
    fn put_back(&mut self, px: Vec<u8>) {
        if self.spare.len() < 2 {
            self.spare.push(px);
        }
    }
}
fn lock(r: &Mutex<Ready>) -> MutexGuard<'_, Ready> {
    r.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Player {
    film: Arc<Film>,
    ready: Arc<Mutex<Ready>>,
    desk: Option<Desk<usize>>,
    ahead: usize,
    next: usize,
    shown: Option<usize>,
}
impl Player {
    pub fn new(film: Film) -> Self {
        let bytes = film.size[0] as usize * film.size[1] as usize * 4;
        let ahead = (MOST / bytes.max(1)).clamp(LEAST, AHEAD);
        Self { film: Arc::new(film), ready: Arc::default(), desk: None, ahead, next: 0, shown: None }
    }
    pub fn film(&self) -> &Film {
        &self.film
    }
    pub fn fault(&self) -> Option<String> {
        lock(&self.ready).fault.take()
    }
    pub fn give_back(&self, px: Vec<u8>) {
        lock(&self.ready).put_back(px);
    }
    pub fn show(&mut self, n: usize, exact: bool) -> Option<Vec<u8>> {
        let n = n.min(self.film.count() - 1);
        let wait = exact || self.shown.is_none() || alone();
        let just = |s: usize| s == n || (!wait && s > n && s - n < self.ahead);
        let px = if self.shown.is_some_and(just) { None } else { self.take(n, wait) };
        if !exact && !alone() {
            self.order(n);
        }
        px
    }
    fn take(&mut self, n: usize, wait: bool) -> Option<Vec<u8>> {
        let (found, mut px) = {
            let mut r = lock(&self.ready);
            r.now = n;
            let later = r.done.split_off(&(n + 1));
            let mut old = std::mem::replace(&mut r.done, later);
            let best = old.pop_last();
            old.into_values().for_each(|px| r.put_back(px));
            let found = match best {
                Some(b) if b.0 == n || !wait => Some(b),
                Some(b) => {
                    r.put_back(b.1);
                    None
                }
                None => None,
            };
            (found, if wait { r.spare.pop().unwrap_or_default() } else { vec![] })
        };
        if let Some((k, px)) = found {
            self.shown = Some(k);
            return Some(px);
        }
        if !wait {
            return None;
        }
        self.shown = Some(n);
        match self.film.picture(n, &mut px) {
            Ok(()) => Some(px),
            Err(e) => {
                lock(&self.ready).fault = Some(format!("{e:#}"));
                None
            }
        }
    }
    fn order(&mut self, n: usize) {
        lock(&self.ready).now = n;
        let (first, end) = (n + usize::from(self.shown == Some(n)), (n + self.ahead + 1).min(self.film.count()));
        if !(first..=end).contains(&self.next) {
            self.next = first;
        }
        if self.next == end {
            return;
        }
        let (film, there, ahead) = (self.film.clone(), self.ready.clone(), self.ahead);
        let desk = self.desk.get_or_insert_with(|| Desk::open("video", move |k| unpack(&film, &there, ahead, k)));
        (self.next..end).for_each(|k| desk.send(k));
        self.next = end;
    }
    #[cfg(test)]
    pub(crate) fn settle(&self) -> usize {
        self.desk.iter().for_each(Desk::settle);
        lock(&self.ready).done.len()
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        let mut r = lock(&self.ready);
        (r.over, r.done, r.spare) = (true, BTreeMap::new(), vec![]);
    }
}
fn unpack(film: &Film, there: &Mutex<Ready>, ahead: usize, k: usize) {
    let mut px = {
        let mut r = lock(there);
        if r.over || k < r.now || k > r.now + ahead || r.done.contains_key(&k) {
            return;
        }
        r.spare.pop().unwrap_or_default()
    };
    let done = film.picture(k, &mut px);
    let mut r = lock(there);
    match done {
        Ok(()) if !r.over => drop(r.done.insert(k, px)),
        Ok(()) => {}
        Err(e) => r.fault = Some(format!("{e:#}")),
    }
}
