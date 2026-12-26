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
