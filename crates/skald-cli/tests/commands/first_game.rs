use super::{Project, files, here, mcp::Agent};
use serde_json::{Value, json};
use std::fs;

pub const STRIKE: &str = r#"
[strike]
upper = true
key = [
  { t = 0.0, spine = [0, -14, 0], chest = [0, -12, 0] },
  { t = 0.20, ease = "out", spine = [-22, 0, 0], chest = [-24, 4, 0], hand_r = [0.40, 0.12, 0.05], elbow_r = 40 },
  { t = 0.32, ease = "in", spine = [16, -22, 0], chest = [22, -18, 0], hand_r = [-0.06, -0.24, -0.58], move = [0, 0.4] },
  { t = 0.75, spine = [0, -14, 0], chest = [0, -12, 0], hand_r = [0.24, -0.34, -0.30] },
]
"#;
const LANDS: &str = r#"event = [{ t = 0.22, name = "on" }, { t = 0.42, name = "off" }, { t = 0.60, name = "free" }]"#;

fn figure_of(other: &Project, plaza: &Project) {
    let is_ours = |path: &str| {
        let part = path.split('/').next().unwrap();
        path.contains("wanderer") && matches!(part, "models" | "characters" | "anims")
            || part == "textures" && (path.contains("/wood_") || path.contains("/cloth_"))
    };
    for file in files(&other.0) {
        let path = file.strip_prefix(&other.0).unwrap();
        if is_ours(&path.to_string_lossy().replace('\\', "/")) {
            let to = plaza.0.join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(&file, to).unwrap();
        }
    }
    let all = other.read("materials.toml").replace("\r\n", "\n");
    let part = |from: &str, to: &str| {
        let part = &all[all.find(from).unwrap()..];
        part[..part.find(to).unwrap_or(part.len())].to_string()
    };
    let more = part("[wood]", "\n[plank]") + "\n" + &part("[joint]", "\0");
    fs::write(plaza.0.join("materials.toml"), plaza.read("materials.toml") + "\n" + &more).unwrap();
}
const HURT: &str = r#"hurt = [["hips", "chest", 0.2], ["chest", "head", 0.17]]"#;

#[test]
fn a_small_game_is_built_over_mcp_beside_the_open_editor() {
    let place = Project::new("first_game");
    place.works("new plaza --kind empty");
    place.works("new other");
    let [plaza, other] = ["plaza", "other"].map(|name| Project(place.0.join(name), place.1.clone()));
    plaza.works("model new palisade --like palisade --px 256");
    figure_of(&other, &plaza);
    let figure = plaza.read("characters/wanderer.toml");
    let whole: Vec<&str> = figure.lines().filter(|line| !line.starts_with("hurt")).collect();
    fs::write(plaza.0.join("characters/wanderer.toml"), whole.join("\n")).unwrap();
    let anims = plaza.read("anims/wanderer.toml") + STRIKE;
    fs::write(plaza.0.join("anims/wanderer.toml"), &anims).unwrap();
    let scene = plaza.read("scenes/start.toml");
    fs::write(plaza.0.join("scenes/start.toml"), format!("nav = {{ area = [-8, -11, 8, 9] }}\n{scene}")).unwrap();

    let editor = plaza.editor(&json!([{"settle": 60}, {"await": "Claude: End"}]));
    let mut claude = Agent::new(&plaza, "Claude");
    let steps: Vec<Value> = serde_json::from_str(include_str!("plaza/steps.json")).unwrap();
    for step in steps {
        claude.calls("object", step.clone()).unwrap_or_else(|e| panic!("{step}: {e}"));
    }
    let wrong = claude.calls("check", json!({})).unwrap_err();
    assert!(wrong.contains("signal(\"paid\", false)"), "{wrong}");
    assert!(wrong.contains("the attack 'strike' never hits"), "{wrong}");

    fs::write(plaza.0.join("anims/wanderer.toml"), anims + LANDS + "\n").unwrap();
    let wrong = claude.calls("check", json!({})).unwrap_err();
    assert!(wrong.contains("no blow can hit 'hero'") && wrong.contains(HURT), "{wrong}");
    fs::write(plaza.0.join("characters/wanderer.toml"), format!("{HURT}\n{}", whole.join("\n"))).unwrap();
    fs::remove_file(plaza.0.join("bots/look.luau")).unwrap();
    super::copy(&here().join("tests/commands/plaza/scripts"), &plaza.0.join("scripts"));
    super::copy(&here().join("tests/commands/plaza/bots"), &plaza.0.join("bots"));
    fs::copy(here().join("tests/commands/plaza/input.toml"), plaza.0.join("input.toml")).unwrap();
    assert_eq!(claude.calls("check", json!({})), Ok("Everything is fine".into()));
    let played = claude.calls("test", json!({})).unwrap();
    assert!(played.contains("three coins") && played.contains("the guard caught the hero"), "{played}");
    plaza.works("--as Claude edit begin End");
    editor.ends_well();
}
