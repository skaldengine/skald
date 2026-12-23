use super::*;

#[test]
fn every_piece_once_and_in_its_place() {
    for len in [0, 1, 7, 1000, 4097] {
        for grain in [1, 3, 64, 5000] {
            let mut v = vec![0u32; len];
            each_with(&mut v, grain, |k, x| *x += k as u32 * 3 + 1);
            assert!(v.iter().enumerate().all(|(k, x)| *x == k as u32 * 3 + 1), "{len} {grain}");
        }
    }
}
#[test]
fn many_small_jobs_from_many_threads() {
    std::thread::scope(|s| {
        for t in 0..6u64 {
            s.spawn(move || {
                for r in 0..300 {
                    let sum = AtomicU64::new(0);
                    each(50, 4, |k| drop(sum.fetch_add(k as u64 + t, Relaxed)));
                    assert_eq!(sum.into_inner(), 1225 + 50 * t, "round {r}");
                }
            });
        }
    });
}
#[test]
fn jobs_inside_jobs_do_not_block() {
    let sum = AtomicU64::new(0);
    each(40, 1, |_| each(40, 1, |_| drop(sum.fetch_add(1, Relaxed))));
    assert_eq!(sum.into_inner(), 1600);
}
#[test]
fn both_sides_of_a_join() {
    let list = [1, 2, 3];
    let (a, b) = join(|| list.len(), || list.iter().sum::<i32>());
    assert_eq!((a, b), (3, 6));
    // Auch, wenn alle Helfer beschäftigt sind
    let n = join(|| (0..200).map(|k| join(|| k, || k).1).sum::<i32>(), || std::thread::sleep(Duration::from_millis(3)));
    assert_eq!(n.0, 199 * 100);
}
#[test]
fn a_crash_reaches_the_caller() {
    for at in [0, 63] {
        let r = catch_unwind(|| each(64, 1, |k| assert!(k != at, "piece {k}")));
        assert!(r.is_err());
    }
    assert!(catch_unwind(|| join(|| (), || panic!("side"))).is_err());
    // Danach geht es weiter
    each(64, 1, |_| {});
}
#[test]
fn alone_means_this_thread() {
    std::thread::spawn(|| {
        serial(true);
        let me = std::thread::current().id();
        each(100, 1, |_| assert_eq!(std::thread::current().id(), me));
    })
    .join()
    .unwrap();
}
