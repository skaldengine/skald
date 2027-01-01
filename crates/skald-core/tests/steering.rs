mod support;

use skald_core::{
    assets::Assets,
    input::{
        Input,
        steer::steering,
        wheel::{Hold, Rig},
    },
    script::Game,
};
use support::{frame, game, run};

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

struct Play {
    a: Assets,
    g: Game,
}
impl Play {
    fn new(name: &str) -> Self {
        let hands = "return function() return store.hands end";
        let scenes = [("scenes/s.toml", ""), ("scripts/s.luau", ""), ("scenes/t.toml", ""), ("scripts/t.luau", "")];
        let a = game(name, &[&scenes[..], &[("bots/b.luau", hands)]].concat());
        let mut g = Game::new(&a, "s", Default::default()).unwrap();
        g.set_bot(&a, Some("b")).unwrap();
        Self { a, g }
    }
    fn hands(&mut self, t: &str, frames: usize) {
        self.g.eval(&format!("store.hands = {t}")).unwrap();
        run(&mut self.g, &self.a, frames);
    }
    fn wheel(&mut self, t: &str, frames: usize) {
        self.hands(&format!("{{ steering = {{ name = 'Test GT', range = 540, reversed = true, {t} }} }}"), frames);
    }
    fn ask(&mut self, code: &str) -> String {
        self.g.eval(&format!("return tostring({code})")).unwrap().trim_matches('"').into()
    }
    fn near(&mut self, code: &str, want: f32) {
        let got = self.ask(code);
        assert!(got.parse::<f32>().is_ok_and(|v| (v - want).abs() < 0.5), "{code}: {got}, not {want}");
    }
    fn over(&mut self) -> String {
        self.g.eval("local a, b = settings:calibrated() store.over = tostring(a) .. tostring(b)").unwrap();
        self.ask("store.over")
    }
}
#[test]
fn a_bot_plugs_in_a_steering_wheel_and_calibrates_it() {
    let mut p = Play::new("steering_wizard");
    p.hands("nil", 2);
    assert_eq!(p.ask("settings.wheel"), "nil");
    p.g.eval("settings:calibrate('force')").unwrap();
    p.hands("nil", 1);
    assert_eq!(p.over(), "truefalse", "without a wheel nothing is found out");
    p.wheel("turn = 0", 40);
    assert_eq!((p.ask("settings.wheel"), p.ask("input.last")), ("Test GT".into(), "pad".into()));
    p.wheel("turn = -90", 3);
    assert_eq!(p.ask("input.last"), "wheel");
    p.near("input.steer_degrees", -150.0);
    for (step, turn) in [("left", -270), ("right", 270), ("quarter", 90)] {
        p.g.eval(&format!("settings:calibrate('{step}')")).unwrap();
        run(&mut p.g, &p.a, 1);
        assert_eq!(p.ask("settings:measuring().progress"), "0");
        p.wheel(&format!("turn = {turn}"), 22);
        let now = "settings:measuring()";
        assert_eq!((p.ask(&format!("{now}.what")), p.ask(&format!("{now}.axis"))), (step.into(), "1".into()));
        let share: f32 = p.ask(&format!("{now}.progress")).parse().unwrap();
        assert!(share > 0.6 && share < 0.9, "{step}: {share}");
        run(&mut p.g, &p.a, 30);
        assert_eq!((p.over(), p.ask(now)), ("truetrue".into(), "nil".into()), "{step}");
    }
    p.near("settings:get('steering.range')", 540.0);
    p.near("input.steer_degrees", 90.0);
    assert_eq!(p.ask("settings.wheel_pulls"), "unknown");
    p.g.eval("settings:calibrate('force')").unwrap();
    p.wheel("", 1);
    let over = (0..60).any(|_| {
        run(&mut p.g, &p.a, 10);
        p.over() == "truetrue"
    });
    assert!(over && p.ask("settings.wheel_pulls") == "reversed");
    p.hands("nil", 2);
    assert_eq!((p.ask("settings.wheel"), p.ask("input.steer")), ("nil".into(), "nil".into()));
}
#[test]
fn a_bot_presses_a_button_of_its_wheel_while_a_menu_listens() {
    let mut p = Play::new("steering_heard");
    p.wheel("turn = 0", 40);
    p.g.eval("settings:listen('wheel')").unwrap();
    p.wheel("turn = 0, buttons = { 1 }", 1);
    assert_eq!(p.ask("settings:heard()"), "Button1");
    for _ in 0..3 {
        assert_eq!(p.ask("input:down('menu_ok')"), "false");
        run(&mut p.g, &p.a, 1);
    }
    p.wheel("turn = 0", 1);
    p.wheel("turn = 0, buttons = { 1 }", 1);
    assert_eq!(p.ask("input:down('menu_ok')"), "true");
}
#[test]
fn the_wheel_of_a_bot_stays_in_its_hands_in_the_next_scene() {
    let mut p = Play::new("steering_scenes");
    p.wheel("turn = 0", 40);
    p.wheel("turn = -90", 2);
    p.g.eval("world:load('t')").unwrap();
    run(&mut p.g, &p.a, 3);
    assert_eq!(p.g.world.borrow().scene_name, "t");
    assert_eq!(p.ask("settings.wheel"), "Test GT");
    p.near("input.steer_degrees", -150.0);
    p.g.set_bot(&p.a, None).unwrap();
    run(&mut p.g, &p.a, 1);
    assert_eq!((p.ask("settings.wheel"), p.ask("input.steer")), ("nil".into(), "nil".into()));
}
#[test]
fn a_bot_gives_its_gamepad_a_name() {
    let mut p = Play::new("steering_pad");
    p.hands("{ pad = 'Test Pad', x = 0.25 }", 1);
    assert_eq!((p.ask("settings.pad"), p.ask("input.last")), ("Test Pad".into(), "pad".into()));
    assert_eq!((p.ask("settings:sticks().left.x"), p.ask("input.pad")), ("0.25".into(), "true".into()));
    p.hands("{ pad = false, x = 0.25 }", 1);
    assert_eq!((p.ask("settings.pad"), p.ask("input.last")), ("nil".into(), "keys".into()));
    p.g.eval("store.hands = { pad1 = { steering = { name = 'Test GT' } } }").unwrap();
    assert!(p.g.tick(&p.a, frame(), [1920, 1080]).is_err());
}
