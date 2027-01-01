use super::Accel;
use crate::{Crew, Gpu, Pipelines, slow};
use anyhow::{Result, anyhow, bail};
use parking_lot::{Condvar, Mutex};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    time::{Duration, Instant},
};

static UNDER_WAY: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
enum State {
    #[default]
    Unasked,
    Coming,
    There(Arc<Accel>),
    Failed(String),
}
#[derive(Default)]
pub(crate) struct First {
    state: Mutex<State>,
    held: Mutex<bool>,
    free: Condvar,
    news: Condvar,
}
impl First {
    fn ask(&self) -> bool {
        let mut s = self.state.lock();
        let new = matches!(*s, State::Unasked | State::Failed(_));
        if new {
            UNDER_WAY.fetch_add(1, SeqCst);
            *s = State::Coming;
        }
        new
    }
    fn pass(&self) {
        let mut held = self.held.lock();
        while *held {
            self.free.wait(&mut held);
        }
    }
    fn give(&self, made: Result<Accel>) {
        *self.state.lock() = match made {
            Ok(a) => State::There(Arc::new(a)),
            Err(e) => State::Failed(format!("{e:#}")),
        };
        UNDER_WAY.fetch_sub(1, SeqCst);
        self.news.notify_all();
    }
}

pub(crate) fn is_under_way() -> bool {
    UNDER_WAY.load(SeqCst) > 0
}

impl Pipelines {
    pub fn begin_rays(&self) {
        self.gpu().begin_rays(self.crew());
    }
}
impl Gpu {
    fn begin_rays(self: &Arc<Self>, crew: &Arc<Crew>) {
        if self.accel.is_none() || !self.first.ask() {
            return;
        }
        if self.is_paper() && !*self.first.held.lock() {
            return self.first.give(self.make_first());
        }
        let (gpu, crew) = (self.clone(), crew.clone());
        let work = move || {
            let made = match crew.join_in() {
                Some(_turn) => {
                    gpu.first.pass();
                    gpu.make_first()
                }
                None => Err(anyhow!("nobody waits for it any more")),
            };
            gpu.first.give(made);
        };
        if let Err(e) = std::thread::Builder::new().name("first structure".into()).spawn(work) {
            self.first.give(Err(e.into()));
        }
    }
    pub fn hold_rays(&self, on: bool) {
        *self.first.held.lock() = on;
        self.first.free.notify_all();
    }
    fn make_first(&self) -> Result<Accel> {
        let make = || slow("The first structure for ray tracing", || self.box_blas());
        catch_unwind(AssertUnwindSafe(make)).unwrap_or_else(|_| Err(anyhow!("building a box crashed")))
    }
    pub fn is_warming(&self) -> bool {
        matches!(*self.first.state.lock(), State::Coming)
    }
    pub fn warmed(&self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        let mut s = self.first.state.lock();
        while matches!(*s, State::Coming) {
            if self.first.news.wait_until(&mut s, end).timed_out() {
                break;
            }
        }
        !matches!(*s, State::Coming)
    }
    pub fn unit_box(&self) -> Result<Arc<Accel>> {
        let mut s = self.first.state.lock();
        while matches!(*s, State::Coming) {
            self.first.news.wait(&mut s);
        }
        match &*s {
            State::There(a) => Ok(a.clone()),
            State::Failed(e) => bail!("The graphics card could not begin with ray tracing: {e}"),
            _ => bail!("Nobody began with ray tracing on this graphics card"),
        }
    }
}
