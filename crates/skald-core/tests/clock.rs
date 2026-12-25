#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use support::{game, run};

const WEEK: f64 = 7.0 * 86400.0;

#[test]
fn a_second_lasts_a_second_after_a_week() {
    let scene = "[[entity]]\nname = \"a\"\n[[entity]]\nname = \"b\"\npos = [500, 0, 0]\n";
    let a = game("clock_week", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    g.world.borrow_mut().time = WEEK;
    g.eval("before = time.now; world:find('a'):senses({}); world:find('a'):tell(world:find('b'))").unwrap();
    run(&mut g, &a, 60);
    let mut number = |code: &str| g.eval(&format!("return {code}")).unwrap().parse::<f64>().unwrap();
    let gone = number("time.now - before");
    assert!((gone - 1.0).abs() < 1e-3, "a second lasted {gone}");
    let since = number("world:find('a'):knows(world:find('b')).since");
    assert!((since - 1.0).abs() < 1e-3, "the memory is {since} seconds old");
    assert!((g.world.borrow().seconds() - WEEK - 1.0).abs() < 2e-3);
}
