use crate::{Instant, part};
use std::{
    cell::Cell,
    future::poll_fn,
    pin::{Pin, pin},
    task::{Context, Poll, Waker},
    time::Duration,
};

thread_local! {
    static UNTIL: Cell<Option<Instant>> = const { Cell::new(None) };
}

struct Before(Option<Instant>);
impl Drop for Before {
    fn drop(&mut self) {
        UNTIL.set(self.0);
    }
}
pub(crate) fn until() -> Option<Instant> {
    UNTIL.get()
}
pub(crate) fn go_on<T>(work: Pin<&mut (impl Future<Output = T> + ?Sized)>, until: Option<Instant>) -> Poll<T> {
    let _before = Before(UNTIL.replace(until));
    work.poll(&mut Context::from_waker(Waker::noop()))
}

pub fn rest() -> impl Future<Output = ()> + Send {
    let mut rested = false;
    poll_fn(move |_| {
        if rested || until().is_none_or(|u| Instant::now() < u) {
            return Poll::Ready(());
        }
        rested = true;
        Poll::Pending
    })
}
pub fn in_pieces() -> bool {
    until().is_some()
}
pub fn through<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    loop {
        if let Poll::Ready(r) = go_on(work.as_mut(), None) {
            return r;
        }
    }
}
pub fn count_pieces<T>(limit: Duration, work: impl Future<Output = T>) -> (T, u32) {
    let mut work = pin!(work);
    let mut n = 1;
    loop {
        if let Poll::Ready(r) = go_on(work.as_mut(), Some(Instant::now() + limit)) {
            return (r, n);
        }
        n += 1;
    }
}
pub async fn within<T>(name: &'static str, work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    poll_fn(|cx| {
        part!(name);
        work.as_mut().poll(cx)
    })
    .await
}
pub async fn one_by_one<T, R>(all: impl IntoIterator<Item = T>, mut make: impl FnMut(T) -> R) -> Vec<R> {
    let mut out = vec![];
    for x in all {
        out.push(make(x));
        rest().await;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Clock, begin, end};

    async fn sum(n: u32) -> u32 {
        one_by_one(0..n, |k| k).await.into_iter().sum()
    }
    #[test]
    fn work_that_nobody_cuts_runs_through() {
        assert_eq!(through(sum(100)), 4950);
        assert_eq!(count_pieces(Duration::from_secs(60), sum(100)), (4950, 1));
    }
    #[test]
    fn each_rest_ends_a_piece_when_the_time_is_over() {
        assert_eq!(count_pieces(Duration::ZERO, sum(100)), (4950, 101));
    }
    #[test]
    fn what_runs_through_inside_a_piece_is_not_cut() {
        let work = async {
            rest().await;
            let inner = through(async {
                rest().await;
                in_pieces()
            });
            (inner, in_pieces())
        };
        assert_eq!(count_pieces(Duration::ZERO, work), ((false, true), 2));
        assert!(!in_pieces());
    }
    #[test]
    fn a_part_is_open_only_while_its_work_runs() {
        begin(Clock::Wall);
        let mut work = pin!(within("cut", sum(2)));
        for _ in 0..2 {
            assert!(go_on(work.as_mut(), Some(Instant::now())).is_pending());
            part!("between");
        }
        assert!(go_on(work.as_mut(), None).is_ready());
        let all: Vec<_> = end().iter().map(|p| (p.name, p.depth, p.calls)).collect();
        assert_eq!(all, [("frame", 0, 1), ("cut", 1, 3), ("between", 1, 2)]);
    }
}
