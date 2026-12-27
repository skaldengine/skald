use super::{opts, run, say, world};
use skald_core::net::Party;

const LONG: f32 = 30.0;

fn told(p: &mut Party) -> String {
    say(&mut p.host, "local all = table.concat(log, '; '); log = {}; return all")
}
#[test]
fn a_guest_who_prepares_a_scene_keeps_the_seat() {
    let a = world("net_rests");
    let mut p = Party::new(&a, &opts(2, 0.02, 40, false)).unwrap();
    run(&mut p, &a, 2.0);
    say(&mut p.host, "world:load('two')");
    run(&mut p, &a, 1.0);
    told(&mut p);
    p.guests[0].rests = true;
    run(&mut p, &a, LONG);
    say(&mut p.host, "world:find('gate').pos += UP * 3");
    p.guests[0].rests = false;
    run(&mut p, &a, 3.0);
    assert_eq!((p.lost(), p.ready()), (None, true));
    let said = told(&mut p);
    assert!(!["lost", "leave", "back"].iter().any(|w| said.contains(w)), "{said}");
    let gate = "return math.round(world:find('gate').pos.y), #net.players";
    assert_eq!(say(&mut p.guests[0], gate), "4 2");
}
#[test]
fn guests_stay_while_the_host_prepares_a_scene() {
    let a = world("net_rests_host");
    let mut p = Party::new(&a, &opts(2, 0.02, 40, false)).unwrap();
    run(&mut p, &a, 2.0);
    told(&mut p);
    p.host.rests = true;
    run(&mut p, &a, LONG);
    p.host.rests = false;
    run(&mut p, &a, 3.0);
    assert_eq!((p.lost(), p.ready()), (None, true));
    let said = told(&mut p);
    assert!(!["lost", "leave", "back"].iter().any(|w| said.contains(w)), "{said}");
    say(&mut p.host, "world:find('gate').pos += UP * 2");
    run(&mut p, &a, 1.0);
    assert_eq!(say(&mut p.guests[1], "return math.round(world:find('gate').pos.y)"), "3");
}
