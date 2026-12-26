use crate::alone;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{Sender, channel},
    },
    thread::Builder,
};

enum Order<J> {
    Job(J),
    Settle(Sender<()>),
}
type Each<J> = Arc<Mutex<dyn FnMut(J) + Send>>;

pub struct Desk<J> {
    each: Each<J>,
    to: Option<Sender<Order<J>>>,
}
fn work<J>(each: &Each<J>, job: J) {
    let mut each = each.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = catch_unwind(AssertUnwindSafe(|| (*each)(job)));
}
impl<J: Send + 'static> Desk<J> {
    pub fn open(name: &str, each: impl FnMut(J) + Send + 'static) -> Self {
        Self::start(name, alone(), each)
    }
    fn start(name: &str, alone: bool, each: impl FnMut(J) + Send + 'static) -> Self {
        let each: Each<J> = Arc::new(Mutex::new(each));
        if alone {
            return Self { each, to: None };
        }
        let (to, orders) = channel();
        let there = each.clone();
        let serve = move || {
            for o in orders {
                match o {
                    Order::Job(j) => work(&there, j),
                    Order::Settle(told) => drop(told.send(())),
                }
            }
        };
        let thread = Builder::new().name(name.into()).spawn(serve);
        Self { each, to: thread.is_ok().then_some(to) }
    }
    pub fn send(&self, job: J) {
        match &self.to {
            Some(to) => {
                if let Err(e) = to.send(Order::Job(job))
                    && let Order::Job(j) = e.0
                {
                    work(&self.each, j);
                }
            }
            None => work(&self.each, job),
        }
    }
    pub fn settle(&self) {
        let (told, ear) = channel();
        if self.to.as_ref().is_some_and(|to| to.send(Order::Settle(told)).is_ok()) {
            let _ = ear.recv();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::MutexGuard, time::Duration};

    type Seen = Arc<Mutex<Vec<u32>>>;
    fn seen(s: &Seen) -> MutexGuard<'_, Vec<u32>> {
        s.lock().unwrap()
    }
    fn desk(alone: bool, wait: u64) -> (Desk<u32>, Seen) {
        let s = Seen::default();
        let there = s.clone();
        let each = move |n| {
            assert_ne!(n, 13, "a job that crashes");
            std::thread::sleep(Duration::from_millis(wait));
            seen(&there).push(n);
        };
        (Desk::start("desk", alone, each), s)
    }
    #[test]
    fn jobs_are_done_one_after_the_other() {
        let (d, s) = desk(false, 1);
        (0..9).for_each(|n| d.send(n));
        d.settle();
        assert_eq!(*seen(&s), (0..9).collect::<Vec<_>>());
    }
    #[test]
    fn alone_a_job_is_done_at_once() {
        let (d, s) = desk(true, 0);
        d.send(4);
        assert_eq!(*seen(&s), [4]);
        d.settle();
    }
    #[test]
    fn a_crash_does_not_stop_the_desk() {
        for alone in [false, true] {
            let (d, s) = desk(alone, 0);
            [1, 13, 2].map(|n| d.send(n));
            d.settle();
            assert_eq!(*seen(&s), [1, 2]);
        }
    }
    #[test]
    fn what_was_sent_is_done_even_if_the_desk_goes() {
        let (d, s) = desk(false, 1);
        (0..5).for_each(|n| d.send(n));
        drop(d);
        while seen(&s).len() < 5 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
