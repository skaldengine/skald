//! Hunderttausend Menschen: die Regeln der Stadt aus dem Lab auf einem großen Gitter von Straßen. Nur zum Messen:
//!   cargo test --release -p skald-sim --test big -- --ignored --nocapture
use skald_sim::{Flat, Sim, SimDesc, town::col::*};
use std::{fmt::Write, time::Instant};

/// Halbe Kante der Stadt
const HALF: i32 = 1320;

fn plan() -> String {
    let mut t = String::new();
    let mut road = |kind: &str, a: [i32; 2], b: [i32; 2]| {
        writeln!(t, "[[start.road]]\nkind = \"{kind}\"\npoints = [{a:?}, {b:?}]").unwrap();
    };
    for z in (-HALF..=HALF).step_by(44) {
        road("lane", [-HALF, z], [HALF, z]);
    }
    for x in (-HALF..=HALF).step_by(220) {
        road("street", [x, -HALF], [x, HALF]);
    }
    // Streifen Land zwischen den Vierteln
    for (k, z) in (-HALF..HALF).step_by(220).enumerate() {
        let kind = if k % 4 == 3 { "land" } else { "town" };
        let (a, b) = (z + 2, z + 218);
        let area = [[-HALF, a], [HALF, a], [HALF, b], [-HALF, b]];
        writeln!(t, "[[start.zone]]\nkind = \"{kind}\"\narea = {area:?}").unwrap();
    }
    t
}
#[test]
#[ignore = "takes a minute, only for measuring"]
fn a_hundred_thousand() {
    let rules = concat!(env!("CARGO_MANIFEST_DIR"), "/../../games/labor/sims/simulation.toml");
    let files = [("rules.toml".to_string(), std::fs::read_to_string(rules).unwrap()), ("plan.toml".into(), plan())];
    let wide = HALF + 30;
    let set = [
        ("ground.area".to_string(), format!("[-{wide}, -{wide}, {wide}, {wide}]")),
        ("people.start".into(), "100000".into()),
    ];
    let at = Instant::now();
    let mut s = Sim::new(SimDesc::read(&files, &set).unwrap(), &Flat, 5).unwrap();
    let n = |s: &Sim, t: usize| s.stage.tables[t].count();
    println!("{} people, {} buildings after {:.1} s", n(&s, PEOPLE), n(&s, HOUSES), at.elapsed().as_secs_f32());
    let (mut all, mut slow) = (vec![], vec![]);
    for _ in 0..s.clock.per_day() {
        let at = Instant::now();
        s.step();
        all.push(at.elapsed().as_secs_f32() * 1000.0);
        slow.push((all[all.len() - 1], s.clock.tick, s.town.as_ref().unwrap().spent));
    }
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, tick, part) in &slow[..6] {
        println!("{ms:.1} ms at tick {tick}, people, carts, houses, rest: {:?}", part.map(|n| n as f32 / 1e6));
    }
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    all.sort_by(f32::total_cmp);
    let part = |k: f32| all[(all.len() as f32 * k) as usize];
    println!("ms per step: mean {mean:.2}, half below {:.2}, 99 % below {:.2}", part(0.5), part(0.99));
    println!("{} carts", n(&s, CARTS));
    assert!(n(&s, PEOPLE) > 90_000);
}
