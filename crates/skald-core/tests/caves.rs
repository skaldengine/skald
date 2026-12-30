#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use support::{game, run};

const LAND: &str = r#"size = 256
grid = 2
base = 20
[[layer]]
kind = "peak"
at = [0, 0]
radius = 90
height = 40
[[volume]]
kind = "cave"
rough = 0
rows = """
-40 -20 0 4
40 -20 0 4
"""
[[volume]]
kind = "cave"
rough = 0
cell = 1.0
rows = """
0 -20 -40 4
0 -20 40 4
"""
"#;

#[test]
fn nothing_stands_in_the_way_where_two_caves_cross() {
    let files = [("scenes/s.toml", "land = \"l\"\n"), ("scripts/s.luau", ""), ("lands/l.toml", LAND)];
    let a = game("caves_cross", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    let mut far = |from: &str, to: &str| -> f32 {
        let code = format!("local h = world:ray(v3({from}), v3({to}), 70) return h and h.dist or 99");
        g.eval(&code).unwrap().trim().parse().unwrap()
    };
    assert!((far("0, -20, 0", "0, -1, 0") - 2.4).abs() < 0.3, "the floor carries");
    assert!((far("-20, -20, 0", "0, 0, 1") - 4.0).abs() < 0.5, "the wall beside the crossing stands");
    assert!(far("-30, -20, 0", "1, 0, 0") > 65.0, "the way through the first cave is free");
    assert!(far("0, -20, -30", "0, 0, 1") > 65.0, "the way through the second cave is free");
}
