//! Tageszeit und Wetter, wie das Spiel sie erlebt.
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

#[test]
fn guards_see_less_at_night() {
    let a = game("himmel_licht", &[("scenes/s.toml", "[sky]\ntime = 12\n"), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut light = |time: &str| -> f32 {
        g.eval(&format!("world.sky.moon_phase = 0; world.sky.time = {time}")).unwrap();
        run(&mut g, &a, 10);
        g.eval("return nav:light(v3(0, 1, 0))").unwrap().parse().unwrap()
    };
    let (noon, night) = (light("12"), light("0"));
    assert!(noon > 0.9 && night < 0.3, "{noon} {night}");
}
