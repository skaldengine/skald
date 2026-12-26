use super::*;
use crate::rest;
use std::{
    sync::atomic::{AtomicU32, Ordering::*},
    thread::{current, sleep},
};
#[test]
fn work_runs_on_a_thread_of_its_own() {
    let me = current().id();
    let a = start("elsewhere", false, move || (current().id() != me, current().name() == Some("elsewhere")));
    assert_eq!(a.join().unwrap(), (true, true));
    let a = start("soon", false, || 7);
    while !a.is_finished() {
        sleep(Duration::from_millis(1));
    }
    assert_eq!(a.join().unwrap(), 7);
}
#[test]
fn alone_the_work_waits_until_somebody_needs_it() {
    let ran = Arc::new(AtomicU32::new(0));
    let add = |n: u32| {
        let ran = ran.clone();
        start("later", true, move || ran.fetch_add(n, Relaxed))
    };
    let (a, b) = (add(1), add(10));
    assert!(!a.is_finished() && ran.load(Relaxed) == 0);
    assert_eq!(b.join().unwrap(), 0);
    assert!(!a.is_finished() && ran.load(Relaxed) == 10);
    assert!(!spare(Duration::from_secs(1)));
    assert!(a.is_finished());
    assert_eq!((a.join().unwrap(), ran.load(Relaxed)), (10, 11));
}
#[test]
fn spare_time_ends_and_nothing_gets_lost() {
    let ran = Arc::new(AtomicU32::new(0));
    for _ in 0..3 {
        let ran = ran.clone();
        drop(start("dropped", true, move || {
            sleep(Duration::from_millis(3));
            ran.fetch_add(1, Relaxed);
        }));
    }
    assert!(spare(Duration::from_millis(1)));
    assert_eq!(ran.load(Relaxed), 1);
    assert!(!spare(Duration::from_secs(9)));
    assert_eq!(ran.load(Relaxed), 3);
}
#[test]
fn work_may_start_more_work() {
    let a = start("outer", true, || start("inner", true, || 5).join().unwrap() + 1);
    assert_eq!(a.join().unwrap(), 6);
    drop(start("outer", true, || drop(start("inner", true, || ()))));
    assert!(spare(Duration::ZERO));
    assert!(!spare(Duration::ZERO));
}
#[test]
fn a_crash_is_told_to_whoever_joins() {
    for alone in [false, true] {
        assert!(start("crash", alone, || -> () { panic!("beside the game") }).join().is_err());
    }
}
#[test]
fn another_thread_can_join_what_waits_here() {
    let a = start("handed over", true, || 3);
    assert_eq!(std::thread::spawn(move || a.join().unwrap()).join().unwrap(), 3);
    assert!(!spare(Duration::ZERO));
}

fn steps(n: u32) -> impl Future<Output = u32> + Send {
    async move {
        for _ in 1..n {
            rest().await;
        }
        n
    }
}
#[test]
fn alone_long_work_is_cut_where_it_rests() {
    let a = start_in_pieces("cut", true, steps(4));
    for _ in 0..3 {
        assert!(spare(Duration::ZERO) && !a.is_finished());
    }
    assert!(!spare(Duration::ZERO) && a.is_finished());
    assert_eq!(a.join().unwrap(), 4);
}
#[test]
fn whoever_joins_gets_the_rest_at_once() {
    let a = start_in_pieces("cut", true, steps(9));
    assert!(spare(Duration::ZERO));
    assert_eq!(a.join().unwrap(), 9);
    assert!(!spare(Duration::ZERO));
    let a = start_in_pieces("beside", false, async { (steps(3).await, current().name().map(String::from)) });
    assert_eq!(a.join().unwrap(), (3, Some("beside".into())));
}
#[test]
fn long_work_lets_others_have_their_turn() {
    let (long, short) = (start_in_pieces("long", true, steps(5)), start("short", true, || ()));
    assert!(spare(Duration::ZERO) && !short.is_finished());
    assert!(spare(Duration::ZERO) && short.is_finished() && !long.is_finished());
    assert_eq!(long.join().unwrap(), 5);
}
#[test]
fn work_that_waits_for_other_work_is_cut_with_it() {
    let outer = start_in_pieces("outer", true, async {
        let inner = start_in_pieces("inner", true, steps(3));
        inner.settled().await;
        (inner.is_finished(), inner.join().unwrap())
    });
    assert!(spare(Duration::ZERO) && !outer.is_finished());
    let mut turns = 1;
    while spare(Duration::ZERO) {
        turns += 1;
    }
    assert!((2..=4).contains(&turns), "{turns}");
    assert_eq!(outer.join().unwrap(), (true, 3));
}
#[test]
fn a_crash_between_two_pieces_is_told_too() {
    let a = start_in_pieces("crash", true, async {
        rest().await;
        assert!(!crate::in_pieces(), "in the second piece");
    });
    assert!(spare(Duration::ZERO) && !a.is_finished());
    assert!(!spare(Duration::from_secs(9)) && a.is_finished());
    assert!(a.join().is_err() && !crate::in_pieces());
}
