//! Das Bauteil `clip`: Dinge bewegen sich, wie sie in einem anderen Programm animiert wurden.
#[allow(dead_code)]
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

/// Aufgenommene Bewegungen: Ein Rad läuft rund, eine Klappe wartet auf ihren Schalter und geht wieder zurück
#[test]
fn things_move_as_they_were_animated() {
    let scene = r#"
        [[entity]]
        name = "wheel"
        pos = [5, 1, 0]
        rot = [90, 0, 0]
        parts.clip = { file = "clips/mill" }
        [[entity]]
        name = "flap"
        pos = [0, 2, 0]
        parts.clip = { file = "clips/mill", play = "once", needs = ["power"] }
    "#;
    let clips = r#"
        [[track]]
        thing = "wheel"
        clip = "spin"
        secs = 4
        pos = [0, 0, 0, 0, 2, 0, 0, -1, 4, 0, 0, 0]
        turn = [0, 0, 0, 0, 1, 2, 0, 0, 1, 0, 4, 0, 0, 0, -1]
        [[track]]
        thing = "flap"
        clip = "open"
        secs = 0.5
        pos = [0, 0, 0, 0, 0.5, 0, 1, 0]
        size = [0, 1, 0.5, 2]
    "#;
    let s = "parts = require(\"skald/parts\")\ndone = 0\non(\"clip_done\", function() done += 1 end)";
    let a = game("parts_clip", &[("scenes/s.toml", scene), ("clips/mill.toml", clips), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let n = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    g.eval("parts.signal('power', false)").unwrap();
    run(&mut g, &a, 60);
    // Eine Sekunde, ein Viertel herum. Nach vorne heißt für das gedrehte Rad: nach −x
    assert_eq!(n(&mut g, "math.abs(world:find('wheel').pos.x - 4.5) < 0.02"), "true");
    assert_eq!(n(&mut g, "math.abs(world:find('wheel').up.y) < 0.05"), "true");
    assert_eq!(n(&mut g, "world:find('flap').pos.y"), "2");
    g.eval("parts.signal('power', true)").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(
        (n(&mut g, "world:find('flap').pos.y"), n(&mut g, "world:find('flap').scale")),
        ("3".into(), "2".into())
    );
    g.eval("parts.signal('power', false)").unwrap();
    run(&mut g, &a, 60);
    assert_eq!((n(&mut g, "world:find('flap').pos.y"), n(&mut g, "done")), ("2".into(), "2".into()));
}
