use super::{Project, playing::without_a_card};
use serde_json::{Value, json};
use skald_asset::RawMesh;
use std::{fs, thread::sleep, time::Duration};

const BLOCK: &str =
    "\n[[entity]]\nname = \"block\"\nmodel = \"cube\"\npos = [3, 0, 3]\ncollider = { shape = \"mesh\" }\n";

const LONGER_THAN_A_REPORT: Duration = Duration::from_millis(1500);

#[test]
fn a_model_starts_the_scene_again_only_when_its_file_has_changed() {
    let p = Project::cellar("touched");
    fs::write(p.0.join("scenes/start.toml"), p.read("scenes/start.toml") + BLOCK).unwrap();
    let mut dev = without_a_card(&p);
    let file = p.0.join("models/cube.skraw");
    let top = || {
        let hit = p.works("eval return(world:ray(v3(3,9,3),v3(0,-1,0),20).pos.y)");
        hit["result"].as_str().unwrap().parse::<f64>().unwrap()
    };
    let begun = top();
    assert!(begun > 0.1, "{begun}");

    let usual = fs::metadata(&file).unwrap().permissions();
    let mut firm = usual.clone();
    firm.set_readonly(true);
    fs::set_permissions(&file, firm).unwrap();
    fs::set_permissions(&file, usual).unwrap();
    sleep(LONGER_THAN_A_REPORT);
    assert!(!p.0.join("cache/dev/change.json").exists(), "nothing in the file has changed");
    assert_eq!(p.works("state")["last_change"], Value::Null);

    let mut m = RawMesh::load(&file).unwrap();
    m.vertices.iter_mut().for_each(|v| v.pos[1] *= 1.5);
    m.save(&file).unwrap();
    let out = p.command(env!("CARGO_BIN_EXE_skald")).arg("change").output().unwrap();
    let change: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&change["id"], &change["errors"]), (&json!(1), &json!([])), "{change}");
    let now = top();
    assert!((now - begun * 1.5).abs() < 0.01, "the scene has not started again with the new model: {begun}, {now}");
    p.works("quit");
    dev.until("the end", || !p.0.join("cache/dev.json").exists());
}
