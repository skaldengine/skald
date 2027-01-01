mod support;

use skald_core::{
    assets::Assets,
    input::{Input, wheel::Goal},
    script::Game,
};
use support::{frame, game, run};

const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const HUD: &str = "[screen]\nstart = true\n\n[[block]]\nname = \"hud\"\nkind = \"panel\"\nfill = [0, 1, 0, 1]\n\n\
    [[block]]\nname = \"hud/coins\"\nkind = \"text\"\ntext = \"{coins}\"\n\n[preview]\ncoins = 5\n";
const SCENE: &str = "[canvas]\n[[entity]]\nname = \"hero\"\npos = [0, 0]\n";
const SCRIPT: &str = "pauses = 0
function tick()
    if input:pressed('pause') then pauses += 1 end
end";

struct Play {
    a: Assets,
    g: Game,
}
impl Play {
    fn new(name: &str, more: &[(&str, &str)]) -> Self {
        let ready = |like: &str, text: &str| (format!("screens/{like}.toml"), text.replace("NAME", like));
        let own = [
            ready("menu", include_str!("../../skald-edit/src/actions/screen/ready/menu.toml")),
            ready("pause", include_str!("../../skald-edit/src/actions/screen/ready/pause.toml")),
            ready("won", include_str!("../../skald-edit/src/actions/screen/ready/won.toml")),
            ready("lost", include_str!("../../skald-edit/src/actions/screen/ready/lost.toml")),
        ];
        let mut files = vec![("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("screens/hud.toml", HUD)];
        files.extend(own.iter().map(|(f, t)| (f.as_str(), t.as_str())));
        files.extend(more);
        let a = game(name, &files);
        let g = Game::new(&a, "s", Default::default()).unwrap();
        let mut p = Self { a, g };
        p.wait(40);
        p
    }
    fn wait(&mut self, n: usize) {
        run(&mut self.g, &self.a, n);
    }
    fn is(&mut self, code: &str, want: &str) {
        assert_eq!(self.g.eval(&format!("return {code}")).unwrap(), want, "{code}");
    }
    fn send(&mut self, input: Input) {
        self.g.tick(&self.a, input, [1366, 768]).unwrap();
        self.wait(40);
    }
    fn press(&mut self, action: &str) {
        let down = self.a.desk.settings.actions.bit(action).unwrap();
        self.send(Input { down, ..frame() });
    }
    fn point(&mut self, at: [f32; 2]) {
        self.g.tick(&self.a, Input { at: Some(at.into()), ..frame() }, [1366, 768]).unwrap();
    }
    fn click(&mut self, block: &str) {
        let top = self.up();
        let place = self.g.eval(&format!("return require('skald/ui/focus').place('{block}')")).unwrap();
        let place: Vec<f32> = place.split(' ').map(|n| n.parse().unwrap()).collect();
        let at = Some([place[0], place[1]].into());
        self.point([place[0] + 20.0, place[1]]);
        self.point([place[0], place[1]]);
        self.is("require('skald/ui/focus').now().key", &format!("{top}/{block}"));
        let down = self.a.desk.settings.actions.bit("menu_click").unwrap();
        self.send(Input { at, down, ..frame() });
    }
    fn up(&mut self) -> String {
        self.g.eval("local top = require('skald/ui/focus').top() return if top then top.name else 'none'").unwrap()
    }
    #[track_caller]
    fn sees(&mut self, screen: &str) {
        assert_eq!(self.up(), screen);
    }
}
const PICK: &str = "[screen]\nevent = \"pick\"\nmodal = true\n\n[[block]]\nname = \"pick\"\nkind = \"row\"\n\n\
    [[block]]\nname = \"pick/a\"\nkind = \"button\"\ntext = \"A\"\non = \"close\"\n\n\
    [[block]]\nname = \"pick/b\"\nkind = \"button\"\ntext = \"B\"\non = \"close\"\n";
const SETTINGS: &str = "require('skald/menu').is_open()";

#[test]
fn a_whole_game_is_played_with_the_mouse_and_without_a_script_for_its_menus() {
    let mut p = Play::new("menus_mouse", &[]);
    p.sees("menu");
    p.click("menu/settings");
    p.is(SETTINGS, "true");
    p.press("menu_back");
    p.is(SETTINGS, "false");
    p.sees("menu");
    p.click("menu/new");
    p.sees("none");
    p.is("time.scale", "1");
    p.g.eval("store.coins = 4").unwrap();
    p.press("pause");
    p.sees("pause");
    p.is("time.scale, pauses", "0 0");
    p.click("pause/settings");
    p.is(SETTINGS, "true");
    p.press("menu_back");
    p.sees("pause");
    p.click("pause/resume");
    p.sees("none");
    p.is("time.scale, store.coins", "1 4");
    p.g.eval("emit('won', { coins = 9 })").unwrap();
    p.wait(40);
    p.sees("won");
    p.press("pause");
    p.sees("won");
    p.click("won/again");
    p.sees("none");
    p.is("time.scale, store.coins", "1 nil");
    p.g.eval("emit('lost')").unwrap();
    p.wait(40);
    p.sees("lost");
    p.click("lost/menu");
    p.sees("menu");
    p.is("store.coins, world.scene", "nil s");
    p.click("menu/quit");
    assert!(p.g.world.borrow().quit);
}
#[test]
fn a_menu_follows_the_buttons_of_a_steering_wheel_but_not_its_turning() {
    let mut p = Play::new("menus_wheel", &[("screens/pick.toml", PICK)]);
    p.click("menu/new");
    p.g.eval("emit('pick')").unwrap();
    p.wait(40);
    p.sees("pick");
    let now = "require('skald/ui/focus').now().key";
    let turned =
        |x: f32| Input { mv: [x, 0.0].into(), steer: Some(x), steer_turn: Some([x * 270.0, 900.0]), ..frame() };
    p.is(now, "pick/pick/a");
    p.send(turned(0.9));
    p.is(now, "pick/pick/a");
    let down = p.a.desk.settings.actions.bit("menu_right").unwrap();
    p.send(Input { down, ..turned(-0.9) });
    p.is(now, "pick/pick/b");
    p.send(turned(-0.9));
    p.is(now, "pick/pick/b");
    p.send(Input { mv: [-0.9, 0.0].into(), ..frame() });
    p.is(now, "pick/pick/a");
}
#[test]
fn calibrating_opens_without_the_rest_of_the_menu() {
    let mut p = Play::new("menus_calibrate", &[]);
    p.g.world.borrow_mut().desk.wheel = "Wheel".into();
    p.g.eval("require('skald/menu/calibrate').open()").unwrap();
    p.wait(5);
    p.is("#require('skald/menu/base').stack", "1");
    p.is("require('skald/menu/base').say('turn_left') ~= 'turn_left'", "true");
}
#[test]
fn a_quarter_turn_that_was_none_is_asked_for_again() {
    let mut p = Play::new("menus_quarter", &[]);
    p.g.world.borrow_mut().desk.wheel = "Wheel".into();
    p.g.eval("require('skald/menu') require('skald/menu/calibrate').open()").unwrap();
    p.wait(40);
    let goal = |p: &Play| p.g.world.borrow().desk.learn;
    p.press("menu_ok");
    p.press("menu_ok");
    assert_eq!(goal(&p), Goal::of("quarter"));
    for (missed, next) in [(true, "quarter"), (true, "quarter"), (false, "force")] {
        {
            let d = &mut p.g.world.borrow_mut().desk;
            (d.learn, d.learned, d.missed) = (None, Goal::of("quarter"), missed);
        }
        p.wait(3);
        assert_eq!(goal(&p), Goal::of(next));
    }
}
#[test]
fn only_a_mouse_that_moves_takes_the_choice_from_the_keys() {
    let mut p = Play::new("menus_rest", &[]);
    let now = "require('skald/ui/focus').now().key";
    let place = p.g.eval("return require('skald/ui/focus').place('menu/settings')").unwrap();
    let place: Vec<f32> = place.split(' ').map(|n| n.parse().unwrap()).collect();
    let [x, y] = [place[0], place[1]];
    let first = p.g.eval(&format!("return {now}")).unwrap();
    assert_ne!(first, "menu/menu/settings");
    (0..3).for_each(|_| p.point([x, y]));
    p.is(now, &first);
    p.point([x + 2.0, y]);
    p.is(now, &first);
    p.point([x + 10.0, y]);
    p.is(now, "menu/menu/settings");
    let down = p.a.desk.settings.actions.bit("menu_down").unwrap();
    p.g.tick(&p.a, Input { at: Some([x + 10.0, y].into()), down, ..frame() }, [1366, 768]).unwrap();
    let next = p.g.eval(&format!("return {now}")).unwrap();
    assert_ne!(next, "menu/menu/settings");
    (0..3).for_each(|k| p.point([x + 10.0 + k as f32, y]));
    p.is(now, &next);
    p.point([x + 30.0, y]);
    p.is(now, "menu/menu/settings");
}
#[test]
fn the_same_game_is_played_with_keys_or_a_gamepad_alone() {
    let mut p = Play::new("menus_keys", &[]);
    p.sees("menu");
    p.press("menu_back");
    p.sees("menu");
    p.press("menu_ok");
    p.sees("none");
    p.press("pause");
    p.sees("pause");
    p.press("pause");
    p.sees("none");
    p.press("pause");
    ["menu_down", "menu_down", "menu_ok"].iter().for_each(|k| p.press(k));
    p.is(SETTINGS, "true");
    p.press("menu_back");
    ["menu_down", "menu_ok"].iter().for_each(|k| p.press(k));
    p.sees("menu");
    p.press("menu_ok");
    p.g.eval("emit('lost')").unwrap();
    p.wait(40);
    p.sees("lost");
    p.press("menu_ok");
    p.sees("none");
}
#[test]
fn a_menu_leads_to_other_scenes_and_screens_and_records_stay() {
    let level = ("scenes/cave.toml", SCENE);
    let choose = "[screen]\nbegin = true\nmodal = true\n\n[[block]]\nname = \"menu\"\nkind = \"column\"\n\n\
        [[block]]\nname = \"menu/new\"\nkind = \"button\"\ntext = \"Go\"\non = \"new_game:cave\"\n\n\
        [[block]]\nname = \"menu/thanks\"\nkind = \"button\"\ntext = \"Thanks\"\non = \"screen:thanks\"\n";
    let thanks = "[screen]\nmodal = true\n\n[[block]]\nname = \"thanks\"\nkind = \"column\"\n\n\
        [[block]]\nname = \"thanks/next\"\nkind = \"button\"\ntext = \"Next\"\non = \"scene:cave\"\n";
    let files = [level, ("scripts/cave.luau", ""), ("screens/menu.toml", choose), ("screens/thanks.toml", thanks)];
    let mut p = Play::new("menus_scenes", &files);
    p.g.eval("store.coins = 3; store._best = { run = 12 }").unwrap();
    p.click("menu/thanks");
    p.sees("thanks");
    p.press("menu_back");
    p.sees("menu");
    p.click("menu/new");
    p.sees("none");
    p.is("world.scene, store.coins, store._best.run", "cave nil 12");
    p.press("pause");
    p.click("pause/quit");
    p.sees("menu");
    p.is("world.scene, store._best.run", "s 12");
    p.g.eval("store.coins = 3").unwrap();
    p.click("menu/thanks");
    p.click("thanks/next");
    p.is("world.scene, store.coins", "cave 3");
    p.g.eval("store.coins = 8; require('skald/ui/ready').find('restart')()").unwrap();
    p.wait(5);
    p.is("world.scene, store.coins", "cave 3");
}
#[test]
fn a_figure_that_dies_sends_what_opens_the_end() {
    let scene = "[[object]]\nname = \"hero\"\nhealth = { hp = 10, sends = \"lost\" }\n";
    let mut p = Play::new("menus_dies", &[("scenes/s.toml", scene)]);
    p.press("menu_ok");
    p.g.eval("require('skald/health').hurt(world:find('hero'), 20)").unwrap();
    p.wait(40);
    p.sees("lost");
}
#[test]
fn a_flag_at_the_end_of_a_2d_scene_opens_the_other_end() {
    let scene = "[canvas]\n\n[[object]]\nname = \"hero\"\npos = [0, 0]\n\n\
        [[object]]\nname = \"flag\"\npos = [8, 0]\ntrigger = { sends = \"won\" }\n";
    let mut p = Play::new("menus_flag", &[("scenes/s.toml", scene)]);
    p.press("menu_ok");
    p.sees("none");
    p.g.eval("world:find('hero'):teleport(v2(8, 0))").unwrap();
    p.wait(40);
    p.sees("won");
}
#[test]
fn nothing_of_the_game_lies_over_the_first_menu_and_nothing_of_the_menu_over_the_settings() {
    let first = "[screen]\nbegin = true\nmodal = true\n\n\
        [[block]]\nname = \"menu\"\nkind = \"panel\"\nfill = [0, 1, 0, 1]\n\n\
        [[block]]\nname = \"menu/new\"\nkind = \"button\"\ntext = \"Go\"\non = \"new_game\"\n\n\
        [[block]]\nname = \"menu/settings\"\nkind = \"button\"\ntext = \"Settings\"\non = \"settings\"\n";
    let script = "function draw() ui:rect(0, 0, 100, 100, { 1, 0, 0, 1 }) end";
    let mut p = Play::new("menus_first", &[("screens/menu.toml", first), ("scripts/s.luau", script)]);
    let seen = |p: &Play, c: [f32; 4]| p.g.world.borrow().ui.items.iter().any(|i| i.color == c);
    let (red, dark) = ([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 0.7]);
    assert_eq!([GREEN, red, dark].map(|c| seen(&p, c)), [true, false, true]);
    p.click("menu/settings");
    p.is(SETTINGS, "true");
    assert_eq!([GREEN, red].map(|c| seen(&p, c)), [false, false]);
    p.press("menu_back");
    assert_eq!([GREEN, red].map(|c| seen(&p, c)), [true, false]);
    p.click("menu/new");
    assert_eq!([red, dark].map(|c| seen(&p, c)), [true, false]);
}
#[test]
fn a_display_waits_until_the_first_menu_is_gone() {
    let mut p = Play::new("menus_display", &[]);
    let green = |p: &Play| p.g.world.borrow().ui.items.iter().any(|i| i.color == GREEN);
    assert!(!green(&p));
    p.press("menu_ok");
    assert!(green(&p));
}
