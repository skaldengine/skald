use super::{Project, files};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::PathBuf, thread::sleep, time::Duration};

const SCENE: &str = "scenes/start.toml";

fn whole(p: &Project) -> BTreeMap<PathBuf, Vec<u8>> {
    let all = files(&p.0).into_iter().filter(|f| !f.starts_with(p.0.join("cache")));
    all.map(|f| (f.clone(), fs::read(f).unwrap())).collect()
}

#[test]
fn an_upgrade_is_taken_back_while_the_editor_is_open() {
    let open = Project::cellar("upgrade");
    let before = whole(&open);
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"await": "Claude: End"}, {"settle": 60},
        {"click": {"element": "crate", "kind": "row", "inside": "Hierarchy"}},
        {"click": {"element": "Position", "kind": "number", "inside": "Inspector", "nth": 1}},
        {"type": "1.5"}, {"key": "Enter"}, {"wait": 5},
        {"eval": {"code": "return world:find('crate').pos.x", "is": 1.5}}, {"key": "Ctrl+S"}, {"wait": 5},
    ]));
    let log = editor.log.clone();
    let seen = || fs::read_to_string(&log).unwrap().matches("Changed from outside: ").count();
    let calm = || {
        let now = seen();
        sleep(Duration::from_secs(1));
        seen() == now
    };

    open.works("upgrade --objects");
    assert!(open.read(SCENE).contains("[[object]]") && open.read("game.toml").contains("format = 2"));
    editor.until("the editor reads the objects", || seen() > 0 && calm());
    let noticed = seen();
    let told = open.works("upgrade --undo");
    assert!(told["taken_back"].as_array().unwrap().contains(&json!(SCENE)), "{told}");
    editor.until("the editor reads the old files", || seen() > noticed && calm());
    assert_eq!(whole(&open), before);

    open.works("--as Claude edit begin End");
    editor.ends_well();
    let scene = open.read(SCENE);
    assert!(scene.contains("pos = [1.5, 0.4, 0]") && scene.contains("[[entity]]"), "{scene}");
    assert!(!scene.contains("[[object]]") && !open.read("game.toml").contains("format"), "{scene}");
}
