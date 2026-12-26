use super::Play;
use skald_core::{scene::SceneDesc, world::Follow};

const SAY: &str = "local Say = component({ word = \"none\", to = object() })\n\
function Say:start() print(`{self.word} {self.object.name}`) end\n\
function Say:enable() print(`on {self.word}`) end\n\
function Say:disable() print(`off {self.word}`) end\nreturn Say\n";
const SCENE: &str = "[[object]]\nname = \"a\"\nsound = \"bell\"\nsay = { word = \"A\", to = \"b\" }\n\
[[object]]\nname = \"a/b\"\nactive = false\nsay.word = \"B\"\n\
[[object]]\nname = \"eye\"\npos = [0, 5, 0]\ncamera.fov = 33\n\
[[place]]\nmodel = \"worm\"\nsay.word = \"P\"\nrows = \"\"\"\n1 0 0\n2 0 0\n\"\"\"\n";

fn play(name: &str) -> Play {
    Play::new(name, &[("scenes/s.toml", SCENE), ("scripts/components/say.luau", SAY)])
}
#[test]
fn components_in_a_scene_run() {
    let mut p = play("scene");
    let said: Vec<String> = p.said().iter().map(|s| s.trim().to_string()).collect();
    assert_eq!(said, ["A a", "on A", "P", "on P", "P", "on P"]);
    assert_eq!(p.eval("local a = world:find('a') return a:get('say').to == a:find('b'), #a.children"), "true 1");
    p.eval("world:find('a/b').active = true");
    assert_eq!(p.said(), ["B b", "on B"]);
    p.eval("cam:use(world:find('eye'))");
    assert_eq!(p.eval("return cam.fov, cam.pos == v3(0, 5, 0)"), "33 true");
    p.eval("bell = world:find('a'):get('sound') bell.vol = 0.5 other = world:spawn({ sound = 'gong' })");
    assert_eq!(p.eval("return bell.sound, bell.vol, other:get('sound').sound"), "bell 0.5 gong");
    assert_eq!(p.eval("return world:find('a'):drop('sound'), world:find('a'):get('sound') == nil"), "true true");
    p.fine();
}
#[test]
fn a_value_changed_in_the_scene_starts_the_component_anew() {
    let mut p = play("scene_follow");
    p.said();
    let mut f = Follow::adopt(&p.g.world.borrow());
    let new = SCENE.replace("word = \"A\"", "word = \"C\"");
    p.a.unsaved.replace([("scenes/s.toml".into(), new.as_str().into())].into());
    let s = SceneDesc::load(&p.a, "s").unwrap();
    p.g.world.borrow_mut().adapt(&p.a, &mut f, s).unwrap();
    p.steps(1);
    assert_eq!(p.said(), ["off A", "C a", "on C"]);
    assert_eq!(p.eval("local a = world:find('a') return a:get('say').word, a:get('say').to == a:find('b')"), "C true");
    assert_eq!(p.eval("return #world:components('say')"), "4");
    p.fine();
}
