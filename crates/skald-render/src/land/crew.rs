use super::team::{Hurry, Team};
use anyhow::Result;
use std::{
    collections::{HashSet, VecDeque},
    hash::Hash,
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{Receiver, channel},
    },
    time::Duration,
};

pub(super) fn fetch<T>(rx: &Receiver<T>, wait: Duration) -> Option<T> {
    if wait.is_zero() { rx.try_recv().ok() } else { rx.recv_timeout(wait).ok() }
}

struct Desk<K> {
    open: VecDeque<K>,
    busy: HashSet<K>,
    stop: bool,
}
pub struct Crew<K, V> {
    desk: Arc<(Mutex<Desk<K>>, Condvar)>,
    rx: Receiver<(K, V)>,
    team: Arc<Team>,
}
impl<K: Copy + Eq + Hash + Send + 'static, V: Send + 'static> Crew<K, V> {
    pub fn new(name: &str, n: usize, work: impl Fn(K) -> V + Send + Sync + 'static) -> Result<Self> {
        let desk =
            Arc::new((Mutex::new(Desk { open: VecDeque::new(), busy: HashSet::new(), stop: false }), Condvar::new()));
        let (tx, rx) = channel();
        let work = Arc::new(work);
        let team = Arc::new(Team::default());
        for k in 0..n {
            let (desk, tx, work) = (desk.clone(), tx.clone(), work.clone());
            let run = move || {
                while let Some(k) = next(&desk) {
                    if tx.send((k, work(k))).is_err() {
                        return;
                    }
                }
            };
            team.add(format!("{name} {k}"), run)?;
        }
        Ok(Self { desk, rx, team })
    }
    pub fn hurry(&self) -> Hurry {
        self.team.hurry()
    }
    pub fn wish(&self, want: impl Iterator<Item = K>) {
        let mut d = self.desk.0.lock().unwrap();
        d.open = want.filter(|k| !d.busy.contains(k)).collect();
        self.desk.1.notify_all();
    }
    pub fn take(&self, wait: Duration) -> Option<(K, V)> {
        let r = fetch(&self.rx, wait)?;
        self.desk.0.lock().unwrap().busy.remove(&r.0);
        Some(r)
    }
}
fn next<K: Copy + Eq + Hash>(desk: &(Mutex<Desk<K>>, Condvar)) -> Option<K> {
    let mut d = desk.0.lock().unwrap();
    loop {
        if d.stop {
            return None;
        }
        if let Some(k) = d.open.pop_front() {
            d.busy.insert(k);
            return Some(k);
        }
        d = desk.1.wait(d).unwrap();
    }
}
impl<K, V> Drop for Crew<K, V> {
    fn drop(&mut self) {
        {
            let mut d = self.desk.0.lock().unwrap();
            d.stop = true;
        }
        self.desk.1.notify_all();
        self.team.end();
    }
}
