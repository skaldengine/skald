use super::{call, on_files, words};
use crate::{
    dev::{By, Dev},
    mcp,
};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_edit::actions::{ALL, Action, Args, Effect, find};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const LINES: &str = include_str!("../../tests/commands/all.json");

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let place = Self(std::env::temp_dir().join(format!("skald-real-{}-{name}", std::process::id())).join("game"));
        fs::remove_dir_all(&place.0).ok();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skald-scene/tests/objects/game");
        copy(&from, &place.0);
        fs::write(place.0.join("game.toml"), "title = \"t\"\nstart = \"street\"\n").unwrap();
        place
    }
    fn open(&self) -> (Workspace, String) {
        Workspace::of(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."), &self.0)
    }
    fn files(&self) -> BTreeMap<String, String> {
        let (mut out, mut open) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(dir) = open.pop() {
            for path in fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
                let name = path.strip_prefix(&self.0).unwrap().to_string_lossy().replace('\\', "/");
                if name == "cache" || name == ".git" {
                    continue;
                } else if path.is_dir() {
                    open.push(path);
                } else if let Ok(text) = String::from_utf8(fs::read(path).unwrap()) {
                    out.insert(name, text);
                }
            }
        }
        out
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(self.0.parent().unwrap()).ok();
    }
}
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for path in fs::read_dir(from).unwrap().map(|e| e.unwrap().path()) {
        let new = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &new);
        } else {
            fs::write(new, fs::read_to_string(path).unwrap().replace("\r\n", "\n")).unwrap();
        }
    }
}
fn lines() -> Vec<(String, &'static Action, Args)> {
    let all: Value = serde_json::from_str(LINES).unwrap();
    let one = |line: &Value| {
        let line = line.as_str().unwrap().to_string();
        let said: Vec<String> = line.split_whitespace().map(String::from).collect();
        let action = find(ALL, &format!("{}.{}", said[0], said[1])).unwrap();
        let args = words::read(action, &said[2..]).unwrap_or_else(|e| panic!("{line}: {e:#}"));
        (line, action, args)
    };
    all["work"].as_array().unwrap().iter().map(one).collect()
}
fn bare(mut answer: Value) -> Value {
    answer.as_object_mut().unwrap().remove("trash");
    answer
}
fn through(d: &mut Dev, place: &Place, name: &str, args: &Args) -> Result<Value, String> {
    std::thread::scope(|s| {
        let client = s.spawn(|| {
            let (root, game) = place.open();
            call(&root, &game, name, args.clone()).map_err(|e| format!("{e:#}"))
        });
        while !client.is_finished() {
            for r in d.asked() {
                let answer = d.act(None, &r);
                r.answer(answer, Instant::now());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        client.join().unwrap()
    })
}

#[test]
fn every_command_gives_one_answer_in_the_files_over_mcp_and_in_the_dev_mode() {
    let lines = lines();
    for a in ALL.iter().filter(|a| a.group() != "edit" && a.group() != "git") {
        assert!(lines.iter().any(|l| l.1.name == a.name), "{} is missing in tests/commands/all.json", a.name);
    }
    let [files, tool, game] = ["files", "tool", "game"].map(Place::new);
    let before = files.files();
    let (root, name) = game.open();
    let mut d = Dev::start(&root, &name, By::Dev).unwrap();
    let mut steps = 0;
    for (line, action, args) in &lines {
        let old = files.files();
        let (root, name) = files.open();
        let answer = call(&root, &name, action.name, args.clone()).unwrap_or_else(|e| panic!("{line}: {e:#}"));
        let changes = action.effect == Effect::Changes;
        let (in_files, only_folder) = (action.group() == "file", action.name == "file.folder");
        if changes {
            assert!(in_files || !answer["changed"].as_array().unwrap().is_empty(), "{line}: {answer}");
            assert!(answer["undo"].is_string(), "{line}: {answer}");
        }
        let writes = changes && !args.yes("dry");
        steps += usize::from(writes);
        assert_eq!(files.files() != old, writes && !only_folder, "{line}");
        assert!(!only_folder || files.0.join(args.text("path").unwrap()).is_dir(), "{line}");

        let mut with = args.0.clone();
        with.insert("do".into(), json!(action.name.split_once('.').unwrap().1));
        let (root, name) = tool.open();
        let told = mcp::by_group(&root, &name, action.group(), with).unwrap_or_else(|e| panic!("{line}: {e:#}"));
        let answer = bare(answer);
        assert_eq!(bare(told), answer, "over mcp: {line}");
        assert_eq!(tool.files(), files.files(), "over mcp: {line}");

        assert_eq!(through(&mut d, &game, action.name, args).map(bare), Ok(answer), "in the dev mode: {line}");
        assert_eq!(game.files(), files.files(), "in the dev mode: {line}");
    }
    let after = game.files();
    let all = Args::from(json!({"count": steps}));
    let undone = through(&mut d, &game, "edit.undo", &all).unwrap();
    assert_eq!(undone["text"].as_array().unwrap().len(), steps, "{undone}");
    assert_eq!(game.files(), before);
    through(&mut d, &game, "edit.redo", &all).unwrap();
    assert_eq!(game.files(), after);
}
fn timeless(answer: Value) -> Value {
    match answer {
        Value::Object(all) => {
            let lasts = |(key, value): &(String, Value)| {
                !["when", "ago"].contains(&key.as_str()) && (key != "version" || value.is_object())
            };
            Value::Object(all.into_iter().filter(lasts).map(|(key, value)| (key, timeless(value))).collect())
        }
        Value::Array(all) => all.into_iter().map(timeless).collect(),
        other => other,
    }
}
#[test]
fn versions_are_kept_and_brought_back_in_the_files_over_mcp_and_in_the_dev_mode() {
    let [files, tool, game] = ["git_files", "git_tool", "git_game"].map(Place::new);
    let (root, name) = game.open();
    let mut d = Dev::start(&root, &name, By::Dev).unwrap();
    let mut act = |name: &str, args: Value| {
        let (root, own) = files.open();
        let answer = call(&root, &own, name, args.clone().into()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let answer = timeless(answer);
        let (group, short) = name.split_once('.').unwrap();
        let mut with = args.as_object().unwrap().clone();
        with.insert("do".into(), json!(short));
        let (root, own) = tool.open();
        let told = mcp::by_group(&root, &own, group, with).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        assert_eq!(timeless(told), answer, "over mcp: {name}");
        let served = through(&mut d, &game, name, &args.into()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(timeless(served), answer, "in the dev mode: {name}");
        assert_eq!((tool.files(), game.files()), (files.files(), files.files()), "{name}");
        answer
    };
    assert_eq!(act("git.state", json!({}))["started"], json!(false));
    act("git.start", json!({"name": "Mira"}));
    act("object.set", json!({"what": "taxi", "key": "pos", "value": [9, 0, 0], "scene": "street"}));
    assert_eq!(act("git.changes", json!({}))["files"].as_array().unwrap().len(), 1);
    act("git.name", json!({"name": "Mira B."}));
    act("git.keep", json!({"text": "The taxi moved"}));
    let kept = files.files();
    act("object.set", json!({"what": "taxi", "key": "pos", "value": [1, 0, 0], "scene": "street"}));
    assert!(files.files() != kept);
    act("git.back", json!({"version": "last"}));
    assert!(files.files() == kept);
    let all = act("git.history", json!({}));
    let texts: Vec<&str> = all["versions"].as_array().unwrap().iter().map(|v| v["text"].as_str().unwrap()).collect();
    let back = ["Back to \"The taxi moved\"", "Before going back to \"The taxi moved\""];
    assert_eq!(texts, [back[0], back[1], "The taxi moved", "The first version"]);
}
#[test]
fn a_component_that_is_not_saved_yet_is_known() {
    let place = Place::new("unsaved");
    let (root, name) = place.open();
    let folder = skald_core::assets::Folder::open(&root, &name).unwrap();
    let mut p = skald_edit::Project::new(&folder.game);
    super::act(&mut p, &folder, None, "component.new", &json!({"name": "horn"}).into()).unwrap();
    assert!(p.is_dirty());
    let give = json!({"what": "taxi", "name": "horn"});
    on_files(&mut p, &folder, None, "component.add", &give.into()).unwrap();
    assert!(place.files()["scenes/street.toml"].contains("horn = true"));
}
