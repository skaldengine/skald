mod causes;
mod files;
mod tables;
mod view;

use crate::{Frame, Pass, Rule, Section, Tape};

pub fn section(name: &'static str, depth: u8, ms: f32, own_ms: f32) -> Section {
    Section { name, depth, calls: 1, ms, own_ms }
}
pub fn calm(script: f32, physics: f32, draw: f32, wait: f32) -> Frame {
    let step = script + physics;
    let work = step + draw;
    Frame {
        ms: work + wait,
        scene: "yard",
        sections: vec![
            section("frame", 0, work + wait, 0.0),
            section("step", 1, step, 0.0),
            section("script", 2, script, script),
            section("physics", 2, physics, physics),
            section("draw", 1, draw + wait, draw),
            section(crate::WAIT, 2, wait, wait),
        ],
        passes: vec![Pass { name: "geometry", ms: 4.0 }, Pass { name: "light (rt)", ms: 3.0 }],
        card_ms: 7.0,
        ..Frame::default()
    }
}
pub fn play(n: usize) -> Tape {
    let mut t = Tape::new(Rule::PICTURES, 600);
    (0..n).for_each(|_| add(&mut t, calm(1.0, 1.0, 1.0, 13.6)));
    t
}
pub fn add(t: &mut Tape, f: Frame) {
    let at = t.back(0).map_or(0.0, |f| f.at + f64::from(f.ms) / 1000.0);
    let next = t.open();
    *next = Frame { nr: next.nr, at, ..f };
}

#[test]
fn the_ring_keeps_the_last_frames_and_uses_their_lists_again() {
    let mut t = Tape::new(Rule::PICTURES, 10);
    for k in 0..25 {
        add(&mut t, calm(k as f32, 0.0, 0.0, 0.0));
    }
    assert_eq!((t.frames.len(), t.frames[0].nr, t.back(0).unwrap().nr), (10, 16, 25));
    let f = t.open();
    assert!(f.sections.is_empty() && f.sections.capacity() >= 6 && f.nr == 26 && f.scene.is_empty());
}
#[test]
fn only_a_frame_one_can_see_is_a_stutter() {
    let mut t = play(60);
    assert!(t.judge(0).is_none());
    add(&mut t, calm(8.0, 1.0, 1.0, 13.6));
    assert!(t.judge(0).is_none(), "less than one and a half frames");
    add(&mut t, calm(25.0, 1.0, 1.0, 0.0));
    let k = t.judge(0).unwrap();
    assert_eq!((k.frame.nr, k.causes[0].id), (62, "script"));
    assert!((k.usual_ms - 16.6).abs() < 0.01);
    add(&mut t, calm(25.0, 1.0, 1.0, 0.0));
    assert!(t.judge(0).is_none(), "the echo of the first one");
    assert_eq!((t.found, t.stutters.len()), (1, 1));
}
#[test]
fn always_slow_is_no_stutter_and_a_pause_does_not_count() {
    let mut t = Tape::new(Rule::PICTURES, 600);
    for _ in 0..60 {
        add(&mut t, calm(40.0, 1.0, 1.0, 0.0));
        assert!(t.judge(0).is_none());
    }
    let mut t = play(60);
    add(&mut t, calm(500.0, 0.0, 0.0, 0.0));
    t.rest();
    assert!((0..20).all(|_| t.judge(0).is_none()));
    assert!(t.judge(0).is_none(), "the frame before the pause is marked");
}
#[test]
fn what_took_long_belongs_to_every_frame_it_touched() {
    let mut t = play(10);
    let end = t.back(0).unwrap().at;
    t.event("loading", "oak", end + 0.001, 40.0, 5);
    let touched: Vec<u64> = t.frames.iter().filter(|f| !f.events.is_empty()).map(|f| f.nr).collect();
    assert_eq!(touched, [7, 8, 9, 10]);
    let all: f32 = t.frames.iter().map(|f| f.events.first().map_or(0.0, |e| e.overlap(f.ms))).sum();
    assert!((all - 40.0).abs() < 0.1, "{all}");
}
#[test]
fn remembering_a_frame_costs_almost_nothing() {
    let part = |k: usize| skald_work::Part {
        name: if k == 0 { "frame" } else { "script" },
        depth: k.min(3),
        calls: 1,
        ms: 1.0,
        own_ms: 0.1,
        helped_ms: 0.0,
        allocs: 0,
        bytes: 0,
    };
    let parts: Vec<_> = (0..80).map(part).collect();
    let mut t = Tape::new(Rule::PICTURES, 600);
    let begin = std::time::Instant::now();
    for _ in 0..5000 {
        let f = t.open();
        f.take(&parts);
        f.passes.extend((0..60).map(|_| Pass { name: "geometry", ms: 0.1 }));
        f.ms = 16.0;
        t.judge(2);
    }
    let ms = begin.elapsed().as_secs_f32() * 1000.0 / 5000.0;
    assert!(ms < 0.05, "{ms} ms for one frame");
}
