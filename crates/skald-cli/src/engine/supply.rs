use super::{detail::LEAST, thrift::SLIM};
use anyhow::{Result, anyhow};
use skald_asset::quietly;
use skald_core::assets::Cooker;
use skald_gpu::{Gpu, Loader};
use skald_render::{GpuMesh, Names, SetImages};
use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

fn hands() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(3, 8)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    Set(String, u32),
    Mesh(String),
}
impl Job {
    fn name(&self) -> (bool, &str) {
        match self {
            Job::Set(n, _) => (true, n),
            Job::Mesh(n) => (false, n),
        }
    }
}
pub enum Piece {
    Set(String, SetImages),
    Mesh(String, Box<GpuMesh>),
}
#[derive(Default)]
struct Desk {
    open: VecDeque<Job>,
    busy: Vec<Job>,
    names: Names,
    calm: bool,
    soon: bool,
    aside: bool,
    slim: bool,
    stop: bool,
}
type Shared = Arc<(Mutex<Desk>, Condvar)>;

pub struct Supply {
    desk: Shared,
    rx: Receiver<(Job, Result<Piece>)>,
    hands: Vec<JoinHandle<()>>,
}
impl Supply {
    pub fn new(gpu: &Arc<Gpu>, cook: &Cooker) -> Result<Self> {
        let desk = Shared::default();
        let (tx, rx) = channel();
        let hands = (0..hands())
            .map(|k| {
                let hand = Hand { nr: k, desk: desk.clone(), cook: cook.clone(), l: Loader::new(gpu)?, tx: tx.clone() };
                Ok(std::thread::Builder::new().name(format!("supply {k}")).spawn(move || hand.work())?)
            })
            .collect::<Result<_>>()?;
        Ok(Self { desk, rx, hands })
    }
    pub fn wish(&self, jobs: Vec<Job>, names: Names) {
        let mut d = self.desk.0.lock().unwrap();
        d.open = jobs.into_iter().filter(|j| !d.busy.iter().any(|b| b.name() == j.name())).collect();
        d.names = names;
        self.desk.1.notify_all();
    }
    pub fn calm(&self, on: bool) {
        {
            let mut d = self.desk.0.lock().unwrap();
            (d.calm, d.aside) = (on, d.aside && on);
        }
        self.desk.1.notify_all();
    }
    pub fn soon(&self) {
        self.desk.0.lock().unwrap().soon = true;
    }
    pub fn aside(&self) {
        let mut d = self.desk.0.lock().unwrap();
        d.aside = d.soon;
    }
    pub fn slim(&self, on: bool) {
        self.desk.0.lock().unwrap().slim = on;
    }
    pub fn idle(&self) -> bool {
        let d = self.desk.0.lock().unwrap();
        d.open.is_empty() && d.busy.is_empty()
    }
    pub fn take(&self, wait: Duration) -> Option<Result<Piece>> {
        let (j, p) = self.rx.recv_timeout(wait).ok()?;
        self.desk.0.lock().unwrap().busy.retain(|b| *b != j);
        Some(p)
    }
}
impl Drop for Supply {
    fn drop(&mut self) {
        {
            let mut d = self.desk.0.lock().unwrap();
            d.stop = true;
            d.open.clear();
        }
        self.desk.1.notify_all();
        self.hands.drain(..).for_each(|h| drop(h.join()));
    }
}

struct How {
    quiet: bool,
    soon: bool,
    slim: bool,
}
struct Hand {
    nr: usize,
    desk: Shared,
    cook: Cooker,
    l: Loader,
    tx: Sender<(Job, Result<Piece>)>,
}
impl Hand {
    fn work(mut self) {
        while let Some((job, names, how)) = self.next() {
            let t = Instant::now();
            job.name().1.clone_into(&mut self.l.what);
            let made = catch_unwind(AssertUnwindSafe(|| quietly(how.quiet, || self.make(&job, &names, &how))));
            let broken = |_| Err(anyhow!("loading '{}' crashed, its file is probably damaged", job.name().1));
            let p = made.unwrap_or_else(broken);
            skald_gpu::mark("loading", job.name().1, t, 0);
            log::debug!("{job:?} ready after {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
            if self.tx.send((job, p)).is_err() {
                break;
            }
        }
    }
    fn next(&mut self) -> Option<(Job, Names, How)> {
        let mut d = self.desk.0.lock().unwrap();
        loop {
            if d.stop {
                return None;
            }
            if (self.nr == 0 || !d.calm)
                && let Some(j) = d.open.pop_front()
            {
                d.busy.push(j.clone());
                self.l.calm = d.calm;
                return Some((j, d.names.clone(), How { quiet: d.calm || d.aside, soon: d.soon, slim: d.slim }));
            }
            if self.nr > 0 && d.calm {
                self.l.rest();
            }
            d = self.desk.1.wait(d).unwrap();
        }
    }
    fn make(&mut self, j: &Job, names: &Names, how: &How) -> Result<Piece> {
        Ok(match j {
            Job::Set(n, top) => {
                let mut top = *top;
                loop {
                    let (mut t, full) =
                        if how.soon { self.cook.set_soon(n, top)? } else { self.cook.set_fit(n, top)? };
                    if how.slim && t[0].size[0].max(t[0].size[1]) >= SLIM {
                        let [color, normal, orm] = t;
                        t = [color, normal, orm.halved()];
                    }
                    let before = self.l.gpu.refusals();
                    match SetImages::ready(&mut self.l, n, &t, full) {
                        Ok(s) => break Piece::Set(n.clone(), s),
                        Err(_) if top > LEAST && self.l.gpu.refusals() > before => top = (top / 4).max(LEAST),
                        Err(e) => return Err(e),
                    }
                }
            }
            Job::Mesh(n) => {
                Piece::Mesh(n.clone(), Box::new(GpuMesh::ready(&mut self.l, n, self.cook.mesh(n)?, names)?))
            }
        })
    }
}
