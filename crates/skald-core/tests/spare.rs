#[allow(dead_code)]
mod support;

use skald_asset::MeshInfo;
use skald_core::{script::Game, tally};
use std::sync::Arc;
use support::{game, run};

const LAND: &str = "size = 256\nseed = 1\nbase = 5\n[[biome]]\nfile = \"wood\"\n";
const WOOD: &str = "[[plant]]\nname = \"pine\"\nmodels = [\"pine\"]\nspacing = 9\ncollide = 0.2\n";
const BOXES: &str = "for k = 0, 99 do
    world:spawn({ pos = v3(k % 10 * 12 - 60, 5.3, k // 10 * 12 - 60), mass = 9,
        collider = { shape = 'box', size = { 0.3, 0.3, 0.3 } } })
end";

#[test]
fn what_sleeps_in_a_wood_seldom_asks_for_its_trunks() {
    let files = [
        ("lands/l.toml", LAND),
        ("biomes/wood.toml", WOOD),
        ("scenes/s.toml", "land = \"l\"\n"),
        ("scripts/s.luau", BOXES),
    ];
    let mut a = game("spare_trunks", &files);
    a.models.insert("pine".into(), Arc::new(MeshInfo::default()));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 900);
    let asked = tally::count("asked for trunks", || run(&mut g, &a, 120));
    assert!((200..600).contains(&asked), "{asked} times in 120 steps, 100 boxes");
}
