//! Nachschub neben dem Spiel: Hintergrund-Threads lesen Netze und Texturen, packen sie aus und legen sie fertig auf die
//! Karte. Das Spiel hängt sie nur noch ein und wartet auf nichts.
use anyhow::{Result, anyhow};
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

/// So viele Threads arbeiten, während das Spiel wartet. Läuft es, ist es einer
fn hands() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get() / 2).clamp(3, 8)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// Textursatz, höchstens so viele Punkte breit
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
    /// Begonnen und noch nicht abgeholt
    busy: Vec<Job>,
    names: Names,
    calm: bool,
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
    /// Alles, was jetzt fehlt, das Wichtigste zuerst. Ersetzt die letzte Liste, Begonnenes läuft zu Ende.
    pub fn wish(&self, jobs: Vec<Job>, names: Names) {
        let mut d = self.desk.0.lock().unwrap();
        d.open = jobs.into_iter().filter(|j| !d.busy.iter().any(|b| b.name() == j.name())).collect();
        d.names = names;
        self.desk.1.notify_all();
    }
    /// `true`: Das Spiel läuft, also sparsam arbeiten
    pub fn calm(&self, on: bool) {
        self.desk.0.lock().unwrap().calm = on;
        self.desk.1.notify_all();
    }
    /// Nichts bestellt und nichts unterwegs
    pub fn idle(&self) -> bool {
        let d = self.desk.0.lock().unwrap();
        d.open.is_empty() && d.busy.is_empty()
    }
    /// Das nächste fertige Stück, wenn es innerhalb dieser Zeit kommt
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

struct Hand {
    nr: usize,
    desk: Shared,
    cook: Cooker,
    l: Loader,
    tx: Sender<(Job, Result<Piece>)>,
}
impl Hand {
    fn work(mut self) {
        while let Some((job, names)) = self.next() {
            let t = Instant::now();
            job.name().1.clone_into(&mut self.l.what);
            // Ein Absturz beim Lesen ist auch eine Antwort. Ohne sie wartete das Spiel ewig auf dieses Stück
            let made = catch_unwind(AssertUnwindSafe(|| self.make(&job, &names)));
            let broken = |_| Err(anyhow!("loading '{}' crashed, its file is probably damaged", job.name().1));
            let p = made.unwrap_or_else(broken);
            skald_gpu::mark("loading", job.name().1, t, 0);
            log::debug!("{job:?} ready after {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
            if self.tx.send((job, p)).is_err() {
                break;
            }
        }
    }
    fn next(&mut self) -> Option<(Job, Names)> {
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
                return Some((j, d.names.clone()));
            }
            if self.nr > 0 && d.calm {
                self.l.rest();
            }
            d = self.desk.1.wait(d).unwrap();
        }
    }
    fn make(&mut self, j: &Job, names: &Names) -> Result<Piece> {
        Ok(match j {
            Job::Set(n, top) => {
                let (t, full) = self.cook.set_fit(n, *top)?;
                Piece::Set(n.clone(), SetImages::ready(&mut self.l, n, &t, full)?)
            }
            Job::Mesh(n) => {
                Piece::Mesh(n.clone(), Box::new(GpuMesh::ready(&mut self.l, n, self.cook.mesh(n)?, names)?))
            }
        })
    }
}
