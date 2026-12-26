use crate::{
    Instant, alone,
    rest::{go_on, through, until},
};
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::poll_fn,
    panic::{AssertUnwindSafe, catch_unwind},
    pin::{Pin, pin},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::Poll,
    thread::{Builder, JoinHandle},
    time::Duration,
};

const STACK: usize = 8 << 20;

enum Work {
    Whole(Box<dyn FnOnce() + Send>),
    Pieces(Pin<Box<dyn Future<Output = ()> + Send>>),
}
struct Errand(Mutex<Option<Work>>);
type Out<T> = Arc<Mutex<Option<std::thread::Result<T>>>>;

thread_local! {
    static WAITING: RefCell<VecDeque<Arc<Errand>>> = const { RefCell::new(VecDeque::new()) };
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
impl Errand {
    fn go_on(&self, until: Option<Instant>) -> bool {
        let mut work = lock(&self.0);
        if let Some(Work::Pieces(w)) = &mut *work
            && go_on(w.as_mut(), until).is_pending()
        {
            return false;
        }
        if let Some(Work::Whole(w)) = work.take() {
            w();
        }
        true
    }
    fn run(&self) {
        while !self.go_on(None) {}
    }
}

pub struct Aside<T> {
    errand: Arc<Errand>,
    out: Out<T>,
    thread: Option<JoinHandle<()>>,
}
pub fn aside<T: Send + 'static>(name: &str, work: impl FnOnce() -> T + Send + 'static) -> Aside<T> {
    start(name, alone(), work)
}
pub fn aside_in_pieces<T: Send + 'static>(name: &str, work: impl Future<Output = T> + Send + 'static) -> Aside<T> {
    start_in_pieces(name, alone(), work)
}
fn start<T: Send + 'static>(name: &str, alone: bool, work: impl FnOnce() -> T + Send + 'static) -> Aside<T> {
    let out = Out::<T>::default();
    let told = out.clone();
    let work = Work::Whole(Box::new(move || {
        let r = catch_unwind(AssertUnwindSafe(work));
        *lock(&told) = Some(r);
    }));
    if alone {
        return wait(work, out);
    }
    let errand = Arc::new(Errand(Mutex::new(Some(work))));
    let there = errand.clone();
    let thread = Builder::new().name(name.into()).stack_size(STACK).spawn(move || there.run()).ok();
    if thread.is_none() {
        errand.run();
    }
    Aside { errand, out, thread }
}
fn start_in_pieces<T: Send + 'static>(
    name: &str,
    alone: bool,
    work: impl Future<Output = T> + Send + 'static,
) -> Aside<T> {
    if !alone {
        return start(name, false, move || through(work));
    }
    let out = Out::<T>::default();
    let told = out.clone();
    let work = Work::Pieces(Box::pin(async move {
        let r = caught(work).await;
        *lock(&told) = Some(r);
    }));
    wait(work, out)
}
async fn caught<T>(work: impl Future<Output = T>) -> std::thread::Result<T> {
    let mut work = pin!(work);
    poll_fn(|cx| match catch_unwind(AssertUnwindSafe(|| work.as_mut().poll(cx))) {
        Ok(p) => p.map(Ok),
        Err(crash) => Poll::Ready(Err(crash)),
    })
    .await
}
fn wait<T>(work: Work, out: Out<T>) -> Aside<T> {
    let errand = Arc::new(Errand(Mutex::new(Some(work))));
    if WAITING.try_with(|w| w.borrow_mut().push_back(errand.clone())).is_err() {
        errand.run();
    }
    Aside { errand, out, thread: None }
}
impl<T> Aside<T> {
    pub fn is_finished(&self) -> bool {
        lock(&self.out).is_some()
    }
    pub fn settled(&self) -> impl Future<Output = ()> + Send + use<T> {
        let errand = self.thread.is_none().then(|| self.errand.clone());
        poll_fn(move |_| match &errand {
            Some(e) if !e.go_on(until()) => Poll::Pending,
            _ => Poll::Ready(()),
        })
    }
    pub fn join(self) -> std::thread::Result<T> {
        let Self { errand, out, thread } = self;
        if let Some(t) = thread {
            t.join()?;
        } else {
            let _ = WAITING.try_with(|w| w.borrow_mut().retain(|e| !Arc::ptr_eq(e, &errand)));
            errand.run();
        }
        let r = lock(&out).take();
        r.unwrap_or_else(|| Err(Box::new("the work beside the game never ended")))
    }
}
pub fn spare(limit: Duration) -> bool {
    let until = Instant::now() + limit;
    while let Some(e) = WAITING.with_borrow_mut(VecDeque::pop_front) {
        if !e.go_on(Some(until)) {
            WAITING.with_borrow_mut(|w| w.push_back(e));
        }
        if Instant::now() >= until {
            break;
        }
    }
    WAITING.with_borrow(|w| !w.is_empty())
}

#[cfg(test)]
mod tests;
