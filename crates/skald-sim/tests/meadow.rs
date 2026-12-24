//! Regeln an einer kleinen Welt: Gras, Hasen, Füchse.
use skald_sim::{Ask, Flat, Sim, SimDesc, table::X};

const MEADOW: &str = r#"
[time]
tick = 0.25
[ground]
area = [-100, -100, 100, 100]
cell = 2
[param]
bite = 0.4
[layer.grass]
start = "0.3 + noise(x, z, 20) * 0.6"
grow = 0.05
[kind.rabbit]
start = 600
speed = 3
most = 20000
fields = { energy = "rand(4, 12)", hunter = { to = "fox" }, state = { choice = ["calm", "afraid"] } }
[kind.fox]
start = 20
speed = 5
fields = { energy = "rand(30, 70)" }
[[rule]]
for = "rabbit"
set = { energy = "energy + grass * bite * 5 * dt - 0.35 * dt", hunter = "nearest(fox, 14)" }
add = { grass = "-0.25 * bite * grass * dt" }
go = "if exists(hunter) then away(hunter) else slope(grass) * 0.4 + wander() * 0.4"
[[rule]]
for = "rabbit"
every = 1
set = { state = "if exists(hunter) then 1 else 0" }
[[rule]]
name = "young"
for = "rabbit"
every = 2
when = "energy > 16"
set = { energy = "energy * 0.5" }
spawn = { kind = "rabbit", count = 1, around = 1, set = { energy = "energy * 0.5" } }
[[rule]]
for = "rabbit"
when = "energy <= 0 or age > 400"
remove = true
event = "starved"
[[rule]]
for = "fox"
set = { energy = "energy - 0.8 * dt" }
go = "toward(nearest(rabbit, 30)) + wander() * 0.3"
[[rule]]
name = "hunt"
for = "fox"
when = "energy < 50"
claim = "nearest(rabbit, 1.2)"
set = { energy = "energy + 30" }
remove = "claimed"
event = "eaten"
[[rule]]
for = "fox"
every = 10
when = "energy > 60 and near(fox, 25) < 2"
set = { energy = "energy * 0.5" }
spawn = { kind = "fox", set = { energy = "energy * 0.5" } }
[[rule]]
for = "fox"
when = "energy <= 0"
remove = true
[series]
afraid = "share(rabbit, state == afraid)"
grass = "mean(cells, grass)"
"#;

fn sim(text: &str, seed: u64) -> Sim {
    let d = SimDesc::read(&[("meadow.toml".into(), text.into())], &[]).unwrap();
    Sim::new(d, &Flat, seed).unwrap()
}
fn fails(change: &str, with: &str) -> String {
    let t = MEADOW.replacen(change, with, 1);
    let d = SimDesc::read(&[("meadow.toml".into(), t)], &[]);
    let e = d.and_then(|d| Sim::new(d, &Flat, 1).map(|_| ())).expect_err(with);
    format!("{e:#}")
}

#[test]
fn a_world_that_lives() {
    let mut s = sim(MEADOW, 3);
    (0..1200).for_each(|_| s.step());
    let (r, f) = (s.table("rabbit").unwrap(), s.table("fox").unwrap());
    let n = |t: usize| s.stage.tables[t].count();
    println!("{} rabbits, {} foxes, {:?}", n(r), n(f), s.spent);
    assert!((50..20_000).contains(&n(r)) && (2..2000).contains(&n(f)), "{} rabbits, {} foxes", n(r), n(f));
    assert!(s.events.iter().any(|e| e.name == "eaten") && s.series.get("grass").unwrap().len() > 4);
    let t = &s.stage.tables[r];
    assert!(t.each().all(|k| t.f(X)[k].is_finite() && t.f(X)[k].abs() <= 100.0));
    let a = Ask::read(&s.stage, "most(rabbit, distance(me))").unwrap();
    assert_eq!(s.stage.ask(&a), 0.0);
}
#[test]
fn the_same_on_every_number_of_cores() {
    let run = |alone| {
        skald_work::serial(alone);
        let mut s = sim(MEADOW, 5);
        (0..400).for_each(|_| s.step());
        s.checksum()
    };
    let one = run(true);
    assert_eq!(one, run(false));
    let mut other = sim(MEADOW, 6);
    (0..400).for_each(|_| other.step());
    assert_ne!(one, other.checksum());
}
#[test]
fn nobody_is_eaten_twice() {
    let t = r#"
[kind.prey]
start = 1
[kind.wolf]
start = 50
fields = { fed = 0 }
[[rule]]
for = "wolf"
claim = "nearest(prey, 1000)"
set = { fed = "fed + 1" }
remove = "claimed"
"#;
    let mut s = sim(t, 1);
    s.step();
    let a = Ask::read(&s.stage, "sum(wolf, fed)").unwrap();
    // Eine Klammer um alles ändert nichts
    let [bare, wrapped] = ["count(wolf, x < 0)", "(count(wolf, x < 0))"].map(|t| {
        let a = Ask::read(&s.stage, t).unwrap();
        s.stage.ask(&a)
    });
    assert!(bare == wrapped && bare < 50.0, "{bare} {wrapped}");
    assert_eq!(s.stage.ask(&a), 1.0);
    assert_eq!(s.stage.tables[s.table("prey").unwrap()].count(), 0);
}
#[test]
fn orders_bring_a_crowd_to_a_point() {
    let t = "[kind.man]\nstart = 300\nspeed = 4\n[ground]\narea = [-60, -60, 60, 60]\ncell = 2";
    let mut s = sim(t, 1);
    let man = s.table("man").unwrap();
    let all: Vec<usize> = s.stage.tables[man].each().collect();
    s.send(man, &all, glam::Vec2::new(30.0, 20.0)).unwrap();
    (0..400).for_each(|_| s.step());
    let a = Ask::read(&s.stage, "share(man, length(vec(x - 31, z - 21)) < 14)").unwrap();
    let there = s.stage.ask(&a);
    assert!(there > 0.95, "{there}");
    let close = Ask::read(&s.stage, "mean(man, near(man, 0.4))").unwrap();
    let close = s.stage.ask(&close);
    assert!(close < 0.3, "they stand inside each other: {close}");
}
/// Wer auf dem Weg stirbt, hält den Platz seines Befehls nicht besetzt
#[test]
fn an_order_ends_with_those_who_follow_it() {
    let mut s = sim("[kind.man]\nstart = 9\nspeed = 1\n[ground]\narea = [-60, -60, 60, 60]\ncell = 2", 1);
    let man = s.table("man").unwrap();
    let all: Vec<usize> = s.stage.tables[man].each().collect();
    for (k, r) in all[..8].iter().enumerate() {
        s.send(man, &[*r], glam::Vec2::new(50.0, k as f32)).unwrap();
        s.stage.tables[man].remove(*r);
    }
    s.send(man, &all[8..], glam::Vec2::new(50.0, 50.0)).unwrap();
    assert_eq!(s.orders.len(), 1);
}
#[test]
fn cells_burn() {
    let t = r#"
[ground]
area = [0, 0, 60, 60]
cell = 2
[layer.wood]
start = 1
[layer.fire]
start = "if x > 28 and x < 32 and z > 28 and z < 32 then 1 else 0"
[[rule]]
for = "cells"
when = "fire == 0 and wood > 0.1 and rand() < highest(fire) * 0.4"
set = { fire = 1 }
[[rule]]
for = "cells"
when = "fire > 0"
set = { wood = "wood - 0.1", fire = "if wood > 0.1 then 1 else 0" }
"#;
    let mut s = sim(t, 1);
    let left = Ask::read(&s.stage, "mean(cells, wood)").unwrap();
    (0..20).for_each(|_| s.step());
    let some = s.stage.ask(&left);
    (0..300).for_each(|_| s.step());
    assert!(some < 0.98 && some > 0.3 && s.stage.ask(&left) < 0.1, "{some} {}", s.stage.ask(&left));
}
#[test]
fn mistakes_are_explained() {
    for (change, with, parts) in [
        ("energy > 16", "enrgy > 16", &["'young'", "enrgy", "energy"][..]),
        ("nearest(fox, 14)", "nearest(wolf, 14)", &["wolf", "fox"]),
        ("nearest(fox, 14)", "nearest(rabbit, 14)", &["hunter", "fox"]),
        ("energy < 50", "nearest(rabbit, 2)", &["exists"]),
        ("count = 1", "count = \"wander()\"", &["direction"]),
        ("add = { grass", "add = { gras", &["gras"]),
        ("start = 20", "strat = 20", &["strat"]),
        ("speed = 5", "speed = 0", &["speed"]),
        ("grow = 0.05", "grow = 0.05\n[layer.height]", &["height"]),
    ] {
        let e = fails(change, with);
        assert!(parts.iter().all(|p| e.contains(p)), "{with}: {e}");
    }
}
/// Wörter einer Auswahl gelten hinter `if` und neben dem Feld eines anderen
#[test]
fn words_of_a_choice() {
    let t = r#"
[kind.hen]
start = 4
fields = { state = { choice = ["calm", "afraid"] } }
[kind.dog]
start = 1
fields = { prey = { to = "hen" }, found = 0 }
[[rule]]
for = "hen"
set = { state = "if exists(nearest(dog, 1000)) then afraid else calm" }
[[rule]]
for = "dog"
set = { prey = "nearest(hen, 1000)", found = "if prey.state == afraid then 1 else 0" }
"#;
    let mut s = sim(t, 1);
    (0..3).for_each(|_| s.step());
    for (ask, want) in [("count(hen, state == afraid)", 4.0), ("sum(dog, found)", 1.0)] {
        let a = Ask::read(&s.stage, ask).unwrap();
        assert_eq!(s.stage.ask(&a), want, "{ask}");
    }
}
/// Ein alter Spielstand nimmt die Zahlen, die heute in der Datei stehen, außer ein Skript hat sie geändert
#[test]
fn a_save_keeps_what_a_script_has_set() {
    let text = |bite: f32| format!("[param]\nbite = {bite}\nrain = 1\n[kind.hare]\nstart = 3");
    let mut s = sim(&text(0.5), 1);
    s.stage.params[1].1 = 3.0;
    let d = SimDesc::read(&[("meadow.toml".into(), text(0.25))], &[]).unwrap();
    let new = Sim::load(d, &Flat, &s.save().unwrap()).unwrap();
    assert_eq!(new.stage.params, [("bite".to_string(), 0.25), ("rain".to_string(), 3.0)]);
}
#[test]
fn a_kind_that_dies_out_is_named() {
    let mut s = sim(&MEADOW.replace("start = 600", "start = 0"), 2);
    (0..1200).for_each(|_| s.step());
    let said = skald_sim::trial::stuck(&s).expect("the foxes have nothing to eat");
    println!("{said}");
    assert!(said.contains("no fox left") && said.contains("--try param.bite=0.2,0.4,0.8"), "{said}");
}
#[test]
fn trying_values() {
    let files = [("m.toml".to_string(), MEADOW.to_string())];
    let d = SimDesc::read(&files, &[("param.bite".into(), "0.9".into()), ("kind.fox.start".into(), "3".into())]);
    let d = d.unwrap();
    assert_eq!((d.param["bite"], d.kind["fox"].start), (0.9, 3));
    assert!(SimDesc::read(&files, &[("nothing.here".into(), "1".into())]).is_err());
}
/// `cargo test --release -p skald-sim -- --ignored --nocapture many`
#[test]
#[ignore]
fn many() {
    for (n, wide) in [(100_000, 1000.0), (1_000_000, 3000.0)] {
        let t = MEADOW.replace("start = 600", &format!("start = {n}")).replace("most = 20000", "most = 4000000");
        let t = t.replace("[-100, -100, 100, 100]", &format!("[-{wide}, -{wide}, {wide}, {wide}]"));
        let mut s = sim(&t.replace("cell = 2", "cell = 4"), 3);
        (0..20).for_each(|_| s.step());
        let at = std::time::Instant::now();
        (0..40).for_each(|_| s.step());
        println!("{n}: {:.2} ms per step, {:?}", at.elapsed().as_secs_f32() * 25.0, s.spent);
        for r in &s.rules {
            println!("  {:<20} {:>8} rows {:>6.2} ms", r.name, r.touched, r.spent as f32 * 1e-6);
        }
    }
}
