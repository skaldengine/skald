#[allow(dead_code)]
mod support;

use skald_core::{
    assets::{Assets, Height},
    script::Game,
};
use support::{game, place, run};

const YARD: &str = "[[entity]]\nmodel = \"worm\"\nground = true\ncollider = { shape = \"box\", size = [1, 1, 1] }\n\
                    [[entity]]\nmodel = \"worm\"\npos = [3, 0, 1]\nground = true\n[[light]]\npos = [0, 3, 0]\n";
const HIGH: [(&str, f32); 3] = [("plain", 0.0), ("hill", 7.0), ("table", 12.0)];

fn world(name: &str, zones: &[&str]) -> Assets {
    let zone = |(k, z): (usize, &&str)| {
        format!("[[zone]]\nscene = \"{z}\"\npos = [{}, 0, {}]\nsize = [8, 8]\nnear = 60\n", 400 + k % 6 * 9, k / 6 * 9)
    };
    let zones: String = zones.iter().enumerate().map(zone).collect();
    let scene = format!("height = \"plain.shf\"\n[camera]\npos = [0, 2, 0]\n{zones}");
    let own = |h: &str| format!("height = \"{h}.shf\"\n{YARD}");
    let files = [
        ("scenes/s.toml", &scene[..]),
        ("scenes/yard.toml", YARD),
        ("scenes/hill.toml", &own("hill")),
        ("scenes/table.toml", &own("table")),
        ("scripts/s.luau", ""),
    ];
    let a = game(name, &files);
    for (h, y) in HIGH {
        let (n, step) = if h == "plain" { (65, 20.0) } else { (33, 10.0) };
        let corner = (n - 1) as f32 * step * -0.5;
        Height::save(&place(name).join(format!("games/t/{h}.shf")), n, corner, step, &vec![y; n * n]).unwrap();
    }
    a
}
fn jumped(a: &Assets, one_by_one: bool) -> (Vec<String>, Vec<f32>) {
    skald_work::serial(one_by_one);
    let mut g = Game::new(a, "s", Default::default()).unwrap();
    let before = g.world.borrow().entities.len();
    g.eval("cam.pos = v3(420, 9, 20); cam:cut()").unwrap();
    run(&mut g, a, 1);
    let w = g.world.borrow();
    assert_eq!(w.zone_count().here, w.zone_count().all);
    let there: Vec<_> = w.entities.iter().skip(before).collect();
    let seen = there.iter().map(|e| format!("{} {:?} {:?} {:?}", e.id, e.pos, e.rot, w.whence(e))).collect();
    let high = there.iter().step_by(2).map(|e| e.pos.y.round()).collect();
    skald_work::serial(false);
    (seen, high)
}

#[test]
fn side_by_side_makes_the_same_world_as_one_by_one() {
    let a = world("zones_many", &["yard"; 30]);
    let (seen, high) = jumped(&a, false);
    assert_eq!(high, [0.0; 30]);
    assert_eq!(seen, jumped(&a, true).0);
    let few = world("zones_few", &["yard"]);
    assert_eq!(jumped(&few, false), jumped(&few, true));
}
#[test]
fn a_zone_stands_on_the_ground_that_one_before_it_brought() {
    let zones = ["yard", "yard", "hill", "yard", "yard", "yard", "table", "hill", "table", "yard", "yard", "yard"];
    let a = world("zones_ground", &zones);
    let (seen, high) = jumped(&a, false);
    assert_eq!(high, [0.0, 0.0, 7.0, 7.0, 7.0, 7.0, 12.0, 7.0, 12.0, 12.0, 12.0, 12.0]);
    assert_eq!(seen, jumped(&a, true).0);
}
