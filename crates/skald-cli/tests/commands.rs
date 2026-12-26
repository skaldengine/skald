#[path = "commands/agents.rs"]
mod agents;
#[path = "commands/asking.rs"]
mod asking;
#[path = "commands/first_game.rs"]
mod first_game;
#[path = "commands/gate.rs"]
mod gate;
#[path = "commands/guides.rs"]
mod guides;
#[path = "commands/mcp.rs"]
mod mcp;
#[path = "commands/playing.rs"]
mod playing;

use serde_json::{Value, json};
use skald_start::Once;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::Arc,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(120);

struct Project(PathBuf, Arc<Once>);
impl Project {
    fn new(name: &str) -> Self {
        let top = std::env::temp_dir().join(format!("skald-commands-{}-{name}", std::process::id()));
        fs::remove_dir_all(&top).ok();
        let dir = top.join("cellar");
        fs::create_dir_all(&dir).unwrap();
        Self(dir, Once::shared())
    }
    fn cellar(name: &str) -> Self {
        let p = Self::new(name);
        p.1.assets(&p.0, skald_start::kind("empty").unwrap()).unwrap();
        copy(&here().join("tests/elements/game"), &p.0);
        fs::write(p.0.join("game.toml"), p.read("game.toml") + "load = \"scene\"\n").unwrap();
        p
    }
    fn streets(name: &str) -> Self {
        let p = Self::new(name);
        fs::write(p.0.join("game.toml"), "title = \"t\"\nstart = \"street\"\n").unwrap();
        p.add_streets();
        p
    }
    fn pile(name: &str) -> Self {
        let p = Self::cellar(name);
        p.works("scene new pile");
        let one = "[camera]\npos = [5, 4, 8]\ntarget = [0, 0.6, 0]\n\n[[object]]\nname = \"box\"\nmodel = \"cube\"\n\
                   pos = [1, 0, 0]\n";
        fs::write(p.0.join("scenes/pile.toml"), one).unwrap();
        p
    }
    fn add_streets(&self) {
        copy(&here().join("../skald-scene/tests/objects/game"), &self.0);
    }
    fn user(&self) -> PathBuf {
        self.0.parent().unwrap().join("user")
    }
    fn agents(&self, text: &str) {
        fs::create_dir_all(self.user().join("Skald")).unwrap();
        fs::write(self.user().join("Skald/agents.toml"), text).unwrap();
    }
    fn command(&self, program: &str) -> Command {
        let mut c = Command::new(program);
        c.current_dir(&self.0).env("SKALD_HOME", here().join("../..")).env("APPDATA", self.user());
        c
    }
    fn skald(&self, line: &str) -> Result<Value, String> {
        let out = self.command(env!("CARGO_BIN_EXE_skald")).args(line.split_whitespace()).output().unwrap();
        let [said, wrong] = [&out.stdout, &out.stderr].map(|b| String::from_utf8_lossy(b).into_owned());
        let answer = serde_json::from_str(&said).unwrap_or(json!(said));
        let good = if answer["review"] == "waiting" { 3 } else { 0 };
        let code = out.status.code();
        if code == Some(good) { Ok(answer) } else { Err(format!("ended with {code:?}: {said}{wrong}")) }
    }
    fn works(&self, line: &str) -> Value {
        self.skald(line).unwrap_or_else(|e| panic!("{line}: {e}"))
    }
    fn git(&self, words: &[&str]) -> (bool, String) {
        let who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.autocrlf=false"];
        let out = self.command("git").args(who).args(words).output().unwrap();
        let text = [out.stdout, out.stderr].concat();
        (out.status.success(), String::from_utf8_lossy(&text).into_owned())
    }
    fn commits(&self, text: &str) {
        for words in [&["add", "-A"][..], &["commit", "-qm", text]] {
            let (good, said) = self.git(words);
            assert!(good, "{words:?}: {said}");
        }
    }
    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }
    fn streets_now(&self) -> BTreeMap<PathBuf, String> {
        let game = here().join("../skald-scene/tests/objects/game");
        let all = [
            "scenes/street.toml",
            "scenes/street",
            "scenes/village.toml",
            "scenes/hamlet.toml",
            "scenes/harbour.toml",
            "scripts/harbour.luau",
            "scripts/components",
            "prefabs",
            "lands",
            "moves",
            "cutscenes",
            "screens",
        ];
        let all = all.map(|f| self.0.join(f));
        let all = all.iter().filter(|p| p.exists()).flat_map(|p| if p.is_dir() { files(p) } else { vec![p.clone()] });
        let name = |p: &Path| p.strip_prefix(&self.0).unwrap().to_path_buf();
        let ours = |p: &PathBuf| !p.ends_with("shelf.toml") || game.join(name(p)).exists();
        all.filter(ours).map(|p| (name(&p), fs::read_to_string(&p).unwrap())).collect()
    }
    fn editor(&self, steps: &Value) -> Editor {
        let top = self.0.parent().unwrap();
        fs::write(top.join("steps.json"), steps.to_string()).unwrap();
        let log = File::create(top.join("log.txt")).unwrap();
        let mut c = self.command(env!("CARGO_BIN_EXE_skald"));
        c.args(["edit", "--no-gpu", "--script"]).arg(top.join("steps.json"));
        let child = c.stdout(log.try_clone().unwrap()).stderr(log).spawn().unwrap();
        let mut e = Editor { child, log: top.join("log.txt") };
        e.until("the editor takes commands", || self.0.join("cache/dev.json").exists());
        e
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(self.0.parent().unwrap()).ok();
    }
}
struct Editor {
    child: Child,
    log: PathBuf,
}
impl Editor {
    fn until(&mut self, what: &str, is: impl Fn() -> bool) {
        let end = Instant::now() + PATIENCE;
        while !is() {
            let runs = self.child.try_wait().unwrap().is_none() && Instant::now() < end;
            assert!(runs, "{what} did not happen:\n{}", fs::read_to_string(&self.log).unwrap());
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn ends_well(mut self) {
        assert!(self.child.wait().unwrap().success(), "{}", fs::read_to_string(&self.log).unwrap());
    }
}
impl Drop for Editor {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}
fn here() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn files(dir: &Path) -> Vec<PathBuf> {
    let all = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    all.flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] }).collect()
}
fn copy(from: &Path, to: &Path) {
    for f in files(from) {
        let p = to.join(f.strip_prefix(from).unwrap());
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, fs::read_to_string(f).unwrap().replace("\r\n", "\n")).unwrap();
    }
}

#[test]
fn the_open_editor_answers_like_the_files() {
    let (alone, open) = (Project::streets("alone"), Project::cellar("open"));
    open.agents("ask_before_large_delete = false\n");
    fs::write(alone.0.join("materials.toml"), open.read("materials.toml")).unwrap();
    let _editor = open.editor(&json!([{"settle": 60}, {"wait": 100_000_000}]));
    open.add_streets();
    let before = open.streets_now();
    let all: Value = serde_json::from_str(include_str!("commands/all.json")).unwrap();
    let mut steps = 0;
    for line in all["work"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()) {
        let bare = |mut answer: Value| {
            ["trash", "review", "rev", "news"].map(|key| answer.as_object_mut().unwrap().remove(key));
            answer
        };
        let answer = bare(alone.works(line));
        assert_eq!(bare(open.works(line)), answer, "{line}");
        assert_eq!(open.streets_now(), alone.streets_now(), "{line}");
        steps += usize::from(answer["undo"].is_string() && !line.contains("--dry"));
    }
    for pair in all["fail"].as_array().unwrap() {
        let (line, says) = (pair[0].as_str().unwrap(), pair[1].as_str().unwrap());
        for p in [&alone, &open] {
            let error = p.skald(line).unwrap_err();
            assert!(error.contains(says), "{line}: {error}");
        }
    }
    let after = open.streets_now();
    open.works(&format!("edit undo --count {steps}"));
    assert_eq!(open.streets_now(), before);
    open.works(&format!("edit redo --count {steps}"));
    assert_eq!(open.streets_now(), after);
}

#[test]
fn the_editor_and_an_agent_take_back_only_their_own_steps() {
    let line = "object set taxi pos 5;0;-12 --scene street";
    let label = Project::streets("label").works(&format!("{line} --dry"))["undo"].clone();
    let open = Project::cellar("both");
    let tab = |name: &str| json!({"check": {"element": name, "kind": "tab", "inside": "Scene"}});
    let no_tab = |name: &str| json!({"check": {"element": name, "kind": "tab", "inside": "Scene", "gone": true}});
    let scene = |name: &str| json!({"eval": {"code": "return world.scene", "is": name}});
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"await": &label},
        {"key": "Ctrl+Z"}, {"await": "Nothing of yours to undo"},
        {"run": "scene.rename"}, {"wait": 10}, {"key": "Ctrl+A"}, {"type": "mill"}, {"key": "Enter"},
        {"await": "skald edit undo"}, {"key": "Ctrl+Z"}, {"settle": 60}, tab("start"), no_tab("mill"), scene("start"),
        {"key": "Ctrl+Y"}, {"settle": 60}, tab("mill"), no_tab("start"), scene("mill"),
    ]));
    open.add_streets();
    let before = open.streets_now();
    assert_eq!(open.works(line)["undo"], label);
    editor.until("the renamed scene", || open.0.join("scenes/mill.toml").exists());
    assert_ne!(open.streets_now(), before);
    open.works("edit undo");
    assert_eq!(open.streets_now(), before);
    editor.ends_well();
    assert!(open.0.join("scenes/mill.toml").exists() && !open.0.join("scenes/start.toml").exists());
}

#[test]
fn things_are_set_down_onto_what_is_really_below_them() {
    let p = Project::cellar("ground");
    let one = |head: &str, at: [f32; 3]| format!("[[object]]\n{head}\npos = {at:?}\n\n");
    let cube = |name: &str, at: [f32; 3]| one(&format!("name = \"{name}\"\nmodel = \"cube\""), at);
    let all = [
        one("name = \"floor\"\nmodel = \"plain\"", [0.0; 3]),
        cube("high", [0.3, 5.0, 0.0]),
        cube("low", [0.0, 2.0, 0.0]),
        one("name = \"shelf\"", [4.0, 1.0, 0.0]),
        cube("shelf/box", [0.0, 0.5, 0.0]),
        one("model = \"cube\"", [-5.0, -0.2, 0.0]),
    ];
    fs::write(p.0.join("scenes/pile.toml"), all.concat()).unwrap();
    let line = "object ground high low shelf cube#1 floor --scene pile";
    let answer = p.works(line);
    assert_eq!(answer["changed"].as_array().unwrap().len(), 4, "{answer}");
    assert!(answer["warnings"].to_string().contains("nothing below 'floor'"), "{answer}");
    for (name, y) in [("low", 0.0), ("high", 1.0), ("shelf", -0.5), ("cube#1", 0.0), ("shelf/box", 0.5)] {
        let now = p.works(&format!("object get {name} pos --scene pile"))["objects"][0]["value"][1].clone();
        assert!((now.as_f64().unwrap() - y).abs() < 0.03, "{name}: {now} instead of {y}");
    }
    let again = p.works(line);
    assert!(again["changed"].as_array().unwrap().is_empty(), "{again}");
}

#[test]
fn git_merges_scenes_with_the_installed_driver() {
    let p = Project::streets("git");
    assert!(p.git(&["init", "-q", "-b", "main"]).0);
    p.works("merge-file --install");
    let places = p.read(".gitattributes");
    assert!(places.contains("scenes/**/*.toml merge=skald"), "{places}");
    p.commits("start");
    assert!(p.git(&["checkout", "-qb", "side"]).0);
    p.works("object set taxi pos 9;0;-12");
    p.works("object rename patrol guard");
    p.commits("side");
    assert!(p.git(&["checkout", "-q", "main"]).0);
    p.works("object set taxi rot 45;0;0");
    p.works("object set patrol pos 0;0;7");
    p.works("object add --name bin model=bin");
    p.commits("main");
    let (good, said) = p.git(&["merge", "side", "-m", "both"]);
    assert!(good, "{said}\n{}", p.read("scenes/street.toml"));
    let value = |what: &str, key: &str| p.works(&format!("object get {what} {key}"))["objects"][0]["value"].clone();
    assert_eq!((value("taxi", "pos"), value("taxi", "rot")), (json!([9, 0, -12]), json!([45, 0, 0])));
    assert_eq!((value("guard", "pos"), value("bin", "model.name")), (json!([0, 0, 7]), json!("bin")));

    assert!(p.git(&["checkout", "-qb", "other"]).0);
    p.works("object set taxi pos 1;0;0");
    p.commits("other");
    assert!(p.git(&["checkout", "-q", "main"]).0);
    p.works("object set taxi pos 2;0;0");
    p.works("object set guard pos 0;0;8");
    p.commits("again");
    let (good, said) = p.git(&["merge", "other"]);
    assert!(!good && said.contains("both sides changed pos"), "{said}");
    let text = p.read("scenes/street.toml");
    assert_eq!([text.matches("<<<<<<<").count(), text.matches(">>>>>>>").count()], [1, 1], "{text}");
    assert!(text.contains("pos = [0, 0, 8]"), "{text}");
    let state = p.git(&["status", "--short"]).1;
    assert!(state.contains("UU scenes/street.toml"), "{state}");
}
