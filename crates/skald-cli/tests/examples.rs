use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Top(PathBuf);
impl Top {
    fn new(name: &str) -> Self {
        let top = std::env::temp_dir().join(format!("skald-examples-{}-{name}", std::process::id()));
        fs::remove_dir_all(&top).ok();
        fs::create_dir_all(&top).unwrap();
        Self(top)
    }
    fn skald(&self, dir: &str, args: &[&str]) -> String {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut c = Command::new(env!("CARGO_BIN_EXE_skald"));
        let out = c.current_dir(self.0.join(dir)).env("SKALD_HOME", home).args(args).output().unwrap();
        let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
        assert!(out.status.success(), "{args:?}\n{said}");
        said
    }
}
impl Drop for Top {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

const FILES: [(&str, &str); 7] = [
    ("facts.toml", "[lamp]\nlit = false\n"),
    ("packages/lanterns/example/facts.toml", "[keeper]\nasked = false\n"),
    ("packages/lanterns/example/input.toml", "[[action]]\nname = \"greet\"\nkeys = [\"KeyG\"]\n"),
    ("packages/lanterns/example/dialogue/keeper.talk", "== start\nKeeper: Good evening.\n"),
    ("packages/lanterns/example/dialogue/cast.toml", "[Keeper]\nname = \"Keeper\"\n"),
    ("packages/lanterns/example/ui.toml", "[colors]\n"),
    ("bots/files.luau", GREETS),
];
const GREETS: &str = "-- scene: lanterns/demo
-- time: 10
return function()
    if facts:has('lamp') and facts.keeper.asked then pass('greeted') end
    if #_story('talk') ~= 1 then fail('no conversation') end
    if input:pressed('greet') then facts.keeper.asked = true end
    return { greet = true }
end
";
fn opens_the_example(kind: &str) {
    let top = Top::new(kind);
    top.skald("", &["new", "village", "--kind", kind]);
    top.skald("village", &["package", "new", "lanterns"]);
    top.skald("village", &["package", "add", "lanterns"]);
    let game = top.0.join("village");
    let demo = fs::read_to_string(game.join("packages/lanterns/bots/demo.luau")).unwrap();
    let bot = demo.replace("-- scene: demo", "-- scene: lanterns/demo");
    assert_ne!(bot, demo);
    fs::write(game.join("bots/lanterns.luau"), bot).unwrap();
    top.skald("village", &["test", "lanterns"]);
    for (file, text) in FILES {
        fs::create_dir_all(game.join(file).parent().unwrap()).unwrap();
        fs::write(game.join(file), text).unwrap();
    }
    let said = top.skald("village", &["test", "files"]);
    assert!(said.contains("greeted") && said.contains("runs without ui.toml"), "{said}");
    let scene = |name: &str| json!({"eval": {"code": "return world.scene", "is": name}});
    let steps = json!([
        {"settle": 120}, scene("lanterns/demo"), {"see": "lanterns/demo"},
        {"scene": "start"}, {"settle": 120}, scene("start"),
        {"scene": "lanterns/demo"}, {"settle": 120}, scene("lanterns/demo"),
        {"run": "play.start"}, {"wait": 60}, scene("lanterns/demo"), {"run": "play.stop"}, {"wait": 10},
    ]);
    fs::write(top.0.join("steps.json"), steps.to_string()).unwrap();
    top.skald("village", &["edit", "--no-gpu", "--scene", "lanterns/demo", "--script", "../steps.json"]);
}
#[test]
fn a_game_opens_the_example_of_a_package() {
    opens_the_example("empty");
}
#[test]
fn a_game_in_2d_opens_an_example_in_3d() {
    opens_the_example("topdown2d");
}
