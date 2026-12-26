use super::{Frame, Profile, Recording, Source, WAIT, simple, why};
use skald_profile::{KEEP, Kind, Rule, Tape, list};

fn frame(ms: f32) -> Frame {
    simple(ms, &[("script", ms - 4.0), ("drawing", 2.0), (WAIT, 2.0)], vec![], 1.0)
}
fn add(t: &mut Tape, ms: f32) {
    let next = t.open();
    *next = Frame { nr: next.nr, scene: "yard", ..frame(ms) };
    t.judge(0);
}
fn played(n: usize) -> Tape {
    let mut t = Tape::new(Rule::PICTURES, KEEP);
    (0..n).for_each(|k| add(&mut t, if k == 50 { 70.0 } else { 16.0 }));
    t
}
fn awake() -> Profile {
    Profile { awake: 1, ..Default::default() }
}

#[test]
fn a_stopped_profiler_keeps_its_frame() {
    let mut p = awake();
    (0..KEEP + 5).for_each(|k| p.push(frame(k as f32 + 10.0)));
    assert_eq!((p.now.frames.len(), p.frame().unwrap().nr), (KEEP, KEEP as u64 + 5));
    p.pick = Some(100);
    assert!(!p.wants());
    assert_eq!(p.frame().unwrap().nr, 100);
    p.hold();
    assert!(p.wants());
}
#[test]
fn a_play_is_followed_and_stays_after_it_ended() {
    let (mut p, mut t) = (awake(), played(40));
    p.push(frame(9.0));
    p.begin();
    p.follow(&t, 2);
    assert_eq!((p.now.frames.len(), p.now.stutters.len()), (38, 0));
    (40..60).for_each(|k| add(&mut t, if k == 50 { 70.0 } else { 16.0 }));
    p.follow(&t, 2);
    p.follow(&t, 2);
    let nrs: Vec<u64> = p.now.frames.iter().map(|f| f.nr).collect();
    assert_eq!(nrs, (1..=58).collect::<Vec<u64>>());
    p.end(&t, 2);
    assert_eq!((&p.source, p.shown().frames.len(), p.now.frames.len()), (&Source::Last, 58, 0));
    assert!(!p.wants(), "the measuring of the editor does not wipe the play away");
    p.skip();
    assert_eq!((p.pick, p.why().unwrap().frame.ms), (Some(51), 70.0));
    let (title, causes) = why::causes(&p);
    assert!(title.starts_with("Frame 51 took 70.0 ms"), "{title}");
    assert_eq!(causes[0].id, "script");
    p.begin();
    assert!(p.source == Source::Now && p.pick.is_none() && p.last.is_some());
}
#[test]
fn a_play_without_frames_leaves_the_last_one() {
    let mut p = awake();
    p.end(&played(20), 0);
    p.begin();
    p.end(&Tape::new(Rule::PICTURES, KEEP), 0);
    assert_eq!(p.last.unwrap().frames.len(), 20);
}
#[test]
fn a_mark_compares_only_what_comes_after_it() {
    let mut p = awake();
    (0..30).for_each(|_| p.push(frame(20.0)));
    p.mark();
    (0..5).for_each(|_| p.push(frame(12.0)));
    assert_eq!((p.listed().len(), p.since()), (5, Some(30)));
    let was = p.was.as_ref().unwrap();
    let all = list(&p.listed(), Some(&was.rows), p.by);
    let script = all.iter().find(|i| i.kind == Kind::Part(skald_profile::Lane::Main) && i.name == "script").unwrap();
    assert!((script.by().unwrap() + 8.0).abs() < 0.01);
    p.mark();
    assert!(p.was.is_none() && p.listed().len() == 35);
}
#[test]
fn the_target_comes_from_the_game_until_one_is_chosen() {
    let mut p = Profile::default();
    assert_eq!(p.target_ms().round(), 17.0);
    p.know("yard", None, 30);
    assert_eq!(p.target_ms().round(), 33.0);
    p.switch_target();
    p.know("yard", Some("Card"), 30);
    assert_eq!((p.target_ms().round(), &p.now.card[..]), (17.0, "Card"));
}
#[test]
fn a_recording_from_another_computer_is_noticed() {
    let mut p = Profile::default();
    p.know("yard", Some("Card"), 60);
    let own = Recording { machine: p.now.machine.clone(), card: "Card".into(), ..Default::default() };
    assert!(!p.elsewhere(&own));
    assert!(p.elsewhere(&Recording { card: "Other".into(), ..own }));
}
