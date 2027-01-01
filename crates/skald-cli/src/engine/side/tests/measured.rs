use super::{
    beside::{alone, closed},
    worn::{PLAIN, game},
    *,
};
use crate::{
    dev::{By, Dev, ask},
    engine::steady::{steady, warm_up},
    session::Session,
};
use serde_json::{Value, json};
use std::{
    fs::write,
    thread::{JoinHandle, sleep, spawn},
};

fn asks(p: &Place) -> JoinHandle<Result<Value, String>> {
    let (root, args) = (p.root(), json!({"what": "cpu", "frames": 8}));
    spawn(move || ask(&root, "perf", args.as_object().unwrap().clone()).map_err(|e| format!("{e:#}")))
}
fn pumped(d: &mut Dev, s: &mut Session, what: &str, done: impl Fn(&Dev) -> bool) {
    let begin = Instant::now();
    while !done(d) {
        assert!(begin.elapsed() < PATIENCE, "{what}");
        d.pump(s).unwrap();
        sleep(Duration::from_millis(5));
    }
}
fn measured(d: &mut Dev, s: &mut Session, p: &Place) -> Value {
    let answer = asks(p);
    pumped(d, s, "nothing was measured", |_| answer.is_finished());
    answer.join().unwrap().unwrap()
}
fn draws(s: &Session, glow: &str) -> bool {
    s.e.r.pipelines.own().made.values().any(|t| t.contains(glow))
}

#[test]
fn what_is_measured_after_a_shader_was_saved_is_the_new_one() {
    let _one = alone();
    let Some(p) = game("measured") else { return };
    let glow = p.0.join("games/t/shaders/glow.slang");
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    let mut s = Session::new(e);
    s.paused = true;
    let mut d = Dev::start(&p.root(), "t", By::Dev).unwrap();
    let v = measured(&mut d, &mut s, &p);
    assert!(v.get("waiting").is_none() && v.get("warning").is_none(), "{v}");

    let gate = closed();
    write(&glow, PLAIN.replace("= 1", "= 2")).unwrap();
    pumped(&mut d, &mut s, "nobody noticed the file", Dev::waits);
    let answer = asks(&p);
    pumped(&mut d, &mut s, "the shader is not made beside the game", |d| d.waiting().is_some());
    for _ in 0..40 {
        d.pump(&mut s).unwrap();
        sleep(Duration::from_millis(5));
    }
    assert!(!answer.is_finished() && d.outdated().is_some() && !draws(&s, "s.glow = 2"));
    assert!(!d.being_made().is_empty(), "what is waited for has a name");
    drop(gate);
    pumped(&mut d, &mut s, "nothing was measured", |_| answer.is_finished());
    let v = answer.join().unwrap().unwrap();
    assert!(v.get("waiting").is_none() && v.get("warning").is_none() && draws(&s, "s.glow = 2"), "{v}");

    write(&glow, PLAIN.replace("= 1", "= one")).unwrap();
    pumped(&mut d, &mut s, "nobody noticed the file", Dev::waits);
    let v = measured(&mut d, &mut s, &p);
    let why = v["warning"].as_str().unwrap_or_default();
    assert!(why.contains("the one from before is still drawn") && why.contains("glow.slang"), "{v}");
    assert!(draws(&s, "s.glow = 2"));

    write(&glow, PLAIN.replace("= 1", "= 3")).unwrap();
    pumped(&mut d, &mut s, "nobody noticed the file", Dev::waits);
    let v = measured(&mut d, &mut s, &p);
    assert!(v.get("warning").is_none() && draws(&s, "s.glow = 3"), "{v}");
}
#[test]
fn a_picture_is_drawn_for_a_while_before_it_is_measured() {
    let p = Place::new("warm");
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    let begin = Instant::now();
    let w = warm_up(&mut e, &Eye::default()).unwrap();
    assert!(w.calm || w.making, "a card of paper has no clock: {:?}", w.last);
    assert!(begin.elapsed() >= Duration::from_secs(2) && w.frames >= 100, "{}", w.frames);
    assert!(steady(&mut e, &Eye::default(), 8).unwrap().total.is_finite());
}
