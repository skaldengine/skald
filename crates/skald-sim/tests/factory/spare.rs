use crate::{WORKS, help::*, parts};
use skald_sim::{Sim, factory::Derived, share::Wish};

fn wishes() -> Vec<Wish> {
    let belt = |points: &[[f32; 2]]| Wish::Road { kind: "belt".into(), points: points.to_vec() };
    vec![
        belt(&[[-5.5, 14.5], [4.5, 14.5]]),
        Wish::Build { kind: "shop".into(), at: [5.5, 14.5], yaw: 0.0 },
        Wish::Undo,
        belt(&[[-5.5, 16.5], [4.5, 16.5], [4.5, 18.5]]),
        Wish::Undo,
        Wish::Redo,
        Wish::Zone { kind: None, area: vec![[-10.0, 13.0], [10.0, 13.0], [10.0, 19.9], [-10.0, 19.9]] },
    ]
}
fn derived(s: &Sim) -> Derived {
    s.factory.as_ref().unwrap().derived
}

#[test]
fn a_belt_derives_only_what_follows_from_belts() {
    let mut s = sim(WORKS);
    let was = derived(&s);
    wish(&mut s, wishes().swap_remove(0)).unwrap();
    let want = Derived { ways: was.ways + 1, hands: was.hands + 1, ..was };
    assert_eq!(derived(&s), want);
}

#[test]
fn deriving_less_changes_nothing() {
    for (name, text) in [("works", WORKS.to_string()), ("water", parts::water()), ("wagons", parts::wagons())] {
        let (mut less, mut all) = (sim(&text), sim(&text));
        for (k, w) in wishes().into_iter().enumerate() {
            for s in [&mut less, &mut all] {
                seconds(s, 7.0);
                wish(s, w.clone()).unwrap_or_else(|e| panic!("{name}, wish {k}: {e}"));
            }
            all.factory.as_mut().unwrap().spoil();
            for s in [&mut less, &mut all] {
                seconds(s, 7.0);
            }
            assert_eq!(less.checksum(), all.checksum(), "{name} after wish {k}");
        }
        books(&less);
    }
}
