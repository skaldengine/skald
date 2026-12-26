mod support;
use serde_json::{Value, json};
use skald_edit::Project;
use std::process::Command;
use support::Place;

const LAMP: &str = "[[entity]]\nname = \"lamp\"\nmodel = \"lamp\"\nglow = 1\n";
const BOX: &str = "\n[[entity]]\nname = \"box\"\nmodel = \"box\"\n";

struct Game(Place);
impl Game {
    fn new(name: &str) -> Self {
        let place = Place::new(&format!("git_{name}_{}", std::process::id()), &[("scenes/s.toml", LAMP)]);
        place.write("game.toml", "title = \"t\"\nstart = \"s\"\n");
        place.write("scripts/s.luau", "local a = 1\nlocal b = 2\n");
        place.write("cache/big.bin", "made");
        Self(place)
    }
    fn started(name: &str) -> Self {
        let game = Self::new(name);
        game.act("git.start", json!({"name": "Mira"}));
        game
    }
    fn tried(&self, name: &str, args: Value) -> Result<Value, String> {
        let answer = Project::new(self.0.game()).act(name, &args.into());
        answer.map(|a| json!(a)).map_err(|e| format!("{e:#}"))
    }
    fn act(&self, name: &str, args: Value) -> Value {
        self.tried(name, args).unwrap_or_else(|e| panic!("{name}: {e}"))
    }
    fn wrong(&self, name: &str, args: Value) -> String {
        self.tried(name, args).unwrap_err()
    }
    fn git(&self, args: &[&str]) {
        let done = Command::new("git").current_dir(self.0.game()).args(args).output().unwrap();
        assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
    }
    fn read(&self, file: &str) -> String {
        self.0.read(file).replace("\r\n", "\n")
    }
    fn texts(&self) -> Vec<String> {
        let all = self.act("git.history", json!({}))["versions"].clone();
        all.as_array().unwrap().iter().map(|v| v["text"].as_str().unwrap().to_string()).collect()
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0.0).ok();
    }
}

#[test]
fn a_game_is_kept_changed_and_brought_back() {
    let g = Game::new("round");
    let state = g.act("git.state", json!({}));
    assert_eq!((&state["installed"], &state["started"]), (&json!(true), &json!(false)));
    assert!(g.wrong("git.keep", json!({"text": "x"})).contains("skald git start"));
    let first = g.act("git.start", json!({"name": "Mira"}));
    assert_eq!((&first["files"], &first["version"]["by"]), (&json!(4), &json!("Mira")));
    assert_eq!(g.read(".gitignore"), "/cache\n/dist\n");
    assert_eq!(g.wrong("git.keep", json!({"text": "x"})), "nothing has changed since the last version");

    g.0.write("scenes/s.toml", &(LAMP.replace("glow = 1", "glow = 3") + BOX));
    g.0.write("scripts/s.luau", "local a = 1\nlocal b = 3\n");
    std::fs::remove_file(g.0.game().join(".gitignore")).unwrap();
    g.0.write(".gitignore", "/cache\n/dist\n");
    let files = json!([
        {"file": "scenes/s.toml", "how": "changed", "what": "lamp and box"},
        {"file": "scripts/s.luau", "how": "changed", "what": "1 line added, 1 removed"},
    ]);
    assert_eq!(g.act("git.changes", json!({}))["files"], files);
    let scene = g.act("git.changes", json!({"file": "scenes/s.toml"}));
    let objects = json!([
        {"object": "lamp", "how": "changed", "keys": [{"key": "glow", "old": 1, "new": 3}]},
        {"object": "box", "how": "new", "keys": []},
    ]);
    assert_eq!(scene["objects"], objects);
    let script = g.act("git.changes", json!({"file": "scripts/s.luau"}));
    assert_eq!(script["lines"], json!(["@ 1", "  local a = 1", "- local b = 2", "+ local b = 3"]));
    let second = g.act("git.keep", json!({"text": "Warmer lamp"}));
    assert_eq!((&second["files"], &second["version"]["text"]), (&json!(2), &json!("Warmer lamp")));
    assert_eq!(g.act("git.state", json!({}))["changed"], 0);

    g.0.write("scenes/new.toml", LAMP);
    g.0.write("scenes/s.toml", "");
    let back = g.act("git.back", json!({"version": first["version"]["version"]}));
    assert_eq!(g.read("scenes/s.toml"), LAMP);
    assert!(!g.0.game().join("scenes/new.toml").exists() && g.0.game().join("cache/big.bin").exists());
    let kept = "Before going back to \"The first version\"";
    assert_eq!(g.texts(), ["Back to \"The first version\"", kept, "Warmer lamp", "The first version"]);
    g.act("git.back", json!({"version": back["before"]["version"]}));
    assert_eq!((g.read("scenes/s.toml"), g.read("scenes/new.toml")), (String::new(), LAMP.into()));
    assert_eq!(g.act("git.state", json!({}))["changed"], 0);
}

#[test]
fn one_file_goes_back_alone() {
    let g = Game::started("file");
    g.0.write("scenes/s.toml", &LAMP.replace('1', "2"));
    g.0.write("scripts/s.luau", "local a = 2\n");
    g.act("git.back", json!({"version": "last", "file": "scenes/s.toml"}));
    assert_eq!((g.read("scenes/s.toml"), g.read("scripts/s.luau")), (LAMP.into(), "local a = 2\n".into()));
    assert_eq!(g.act("git.history", json!({"file": "scenes/s.toml"}))["versions"].as_array().unwrap().len(), 3);
    let first = g.act("git.history", json!({}))["versions"][2]["version"].clone();
    assert!(g.wrong("git.back", json!({"version": first, "file": "scenes/s.toml"})).contains("already as it was"));
    assert!(g.wrong("git.back", json!({"version": first, "file": "scenes/x.toml"})).contains("not in that version"));
}

#[test]
fn a_file_keeps_its_line_ends_with_the_settings_of_git_for_windows() {
    let g = Game::started("ends");
    g.git(&["config", "core.autocrlf", "true"]);
    let old = g.0.read("scripts/s.luau");
    g.0.write("scripts/s.luau", "local a = 2\n");
    g.act("git.keep", json!({"text": "two"}));
    g.0.write("scripts/s.luau", &old);
    g.act("git.back", json!({"version": "last"}));
    assert_eq!(g.0.read("scripts/s.luau"), "local a = 2\n");
    g.0.write("scripts/s.luau", "local a = 2\r\n");
    assert_eq!(g.act("git.changes", json!({}))["files"], json!([]));
}
#[test]
fn nothing_is_lost_that_no_version_holds() {
    let g = Game::started("lost");
    g.0.write("notes.txt", "old");
    let with = g.act("git.keep", json!({"text": "Notes"}))["version"]["version"].clone();
    g.git(&["rm", "-q", "--cached", "notes.txt"]);
    g.0.write(".gitignore", "/cache\n/dist\n/notes.txt\n");
    g.act("git.keep", json!({"text": "Notes are mine"}));
    g.0.write("notes.txt", "new and in no version");
    assert!(g.wrong("git.back", json!({"version": with})).starts_with("notes.txt is in that version"));
    assert_eq!(g.read("notes.txt"), "new and in no version");
    assert_eq!(g.texts().len(), 3);
}

#[test]
fn work_that_is_only_in_the_editor_is_saved_first() {
    let g = Game::started("open");
    let mut p = Project::new(g.0.game());
    p.open_scene("s").unwrap();
    let lamp = p.find("s", "lamp").unwrap();
    p.set(lamp, "glow", json!(7)).unwrap();
    let seen = p.act("git.changes", &json!({}).into()).unwrap();
    assert_eq!(seen.warnings, ["not saved yet and not looked at: scenes/s.toml"]);
    p.act("git.back", &json!({"version": "last"}).into()).unwrap();
    assert_eq!((p.get(lamp, "glow"), p.is_dirty()), (Some(json!(1)), false));
    let before = g.act("git.history", json!({}))["versions"][1]["version"].clone();
    p.act("git.back", &json!({"version": before}).into()).unwrap();
    assert_eq!(p.get(lamp, "glow"), Some(json!(7)));
}

#[test]
fn git_keeps_its_own_affairs() {
    let g = Game::started("own");
    g.0.write("scenes/s.toml", BOX);
    let now = g.act("git.history", json!({}))["versions"][0]["version"].as_str().unwrap().to_string();
    g.git(&["checkout", "-q", "--detach"]);
    assert!(g.wrong("git.keep", json!({"text": "x"})).contains("instead of a branch"));
    assert!(g.act("git.state", json!({}))["hindered"].as_str().unwrap().contains("instead of a branch"));
    for version in ["--all", "a..b", "nowhere", ""] {
        assert!(g.wrong("git.back", json!({"version": version})).contains("instead of a branch"));
        assert!(g.wrong("git.changes", json!({"version": version})).starts_with("there is no version"), "{version}");
    }
    assert_eq!(g.act("git.changes", json!({"version": now}))["files"].as_array().unwrap().len(), 4);
}

#[test]
fn a_game_in_a_larger_folder_keeps_only_itself() {
    let g = Game::new("shared");
    let top = &g.0.0;
    std::fs::write(top.join("other.txt"), "a").unwrap();
    let git = |args: &[&str]| {
        let done = Command::new("git").current_dir(top).args(args).output().unwrap();
        String::from_utf8(done.stdout).unwrap()
    };
    git(&["init", "-q"]);
    g.act("git.name", json!({"name": "Mira", "mail": "mira@example.com"}));
    git(&["add", "other.txt"]);
    std::fs::create_dir_all(g.0.game().join("packages/fog")).unwrap();
    Command::new("git").current_dir(g.0.game().join("packages/fog")).args(["init", "-q"]).output().unwrap();
    g.0.write("packages/fog/a.luau", "return 1");
    g.0.write(".gitignore", "/cache\n");
    let kept = g.act("git.keep", json!({"text": "#1 as it is\n\nMore"}));
    assert_eq!(kept["warnings"], json!(["packages/fog has versions of its own and is not part of this one"]));
    assert_eq!(kept["version"]["text"], "#1 as it is");
    let held = git(&["ls-tree", "-r", "--name-only", "HEAD"]);
    let own = ["games/t/.gitignore", "games/t/game.toml", "games/t/scenes/s.toml", "games/t/scripts/s.luau"];
    assert_eq!(held.lines().collect::<Vec<_>>(), own);
    assert!(git(&["status", "--porcelain"]).contains("A  other.txt"));
    assert!(g.wrong("git.start", json!({})).contains("together with the folder around it"));
}
