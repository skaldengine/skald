mod support;

use skald_core::{
    input::{
        Input,
        steer::steering,
        wheel::{Hold, Rig},
    },
    script::Game,
};
use support::{frame, game};

const KEYS: &str = "[[action]]\nname = 'throttle'\nanalog = true\ngroup = 'move'\n\
                    [[action]]\nname = 'horn'\ngroup = 'move'\nwheel = ['Button7']";
const BOT: &str = "return function() return { steering = { turn = -135, throttle = 0.5, buttons = { 7 } } } end";
const SCRIPT: &str = "function tick()
    store.seen = { input.steer, input.steer_degrees, input.steer_range, input:value('throttle') }
    store.horn = input:down('horn')
    input:force({ torque = 3 })
    store.force = input.wheel_force.torque
end";

#[test]
fn a_bot_drives_with_a_steering_wheel() {
    let files = [("scenes/s.toml", ""), ("scripts/s.luau", SCRIPT), ("input.toml", KEYS), ("bots/drive.luau", BOT)];
    let a = game("steering", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.set_bot(&a, Some("drive")).unwrap();
    (0..3).for_each(|_| g.tick(&a, frame(), [1920, 1080]).unwrap());
    let ask = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    let num = |g: &mut Game, k: usize| ask(g, &format!("store.seen[{k}]")).parse::<f32>().unwrap();
    for (k, want) in [(1, -0.5), (2, -135.0), (3, 900.0), (4, 0.5)] {
        let got = num(&mut g, k);
        assert!((got - want).abs() < 0.05, "{k}: {got}");
    }
    assert_eq!((ask(&mut g, "store.horn"), ask(&mut g, "store.force")), ("true".into(), "1".into()));
}
#[test]
fn a_menu_sees_no_steering_and_no_force() {
    let a = game("steering_menu", &[("scenes/s.toml", ""), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let (steer, steer_turn) = steering(&Rig::holding(&Hold { degrees: 90.0, ..Default::default() }));
    g.tick(&a, Input { steer, steer_turn, ..frame() }, [1920, 1080]).unwrap();
    let code = "input:force({ torque = 1 }) input:seize() return tostring(input.steer) .. tostring(input.wheel_force)";
    assert_eq!(g.eval(code).unwrap().trim_matches('"'), "nilnil");
    assert!(g.eval("input:force({ torqe = 1 })").is_err());
}
