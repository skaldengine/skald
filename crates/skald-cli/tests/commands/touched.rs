use super::{Project, playing::without_a_card};
use serde_json::{Value, json};
use skald_asset::RawMesh;
use std::{fs, thread::sleep, time::Duration};

const LONGER_THAN_A_REPORT: Duration = Duration::from_millis(1500);

#[test]
fn a_model_starts_the_scene_again_only_when_its_file_has_changed() {
    let p = Project::cellar("touched");
    let mut dev = without_a_card(&p);
    let file = p.0.join("models/cube.skraw");
    let at = || p.works("query crate")["entities"][0]["pos"][0].as_f64().unwrap();
    let begun = at();
    p.works("eval world:find('crate').pos=v3(3,0,0)");
    assert_eq!(at(), 3.0);

    let usual = fs::metadata(&file).unwrap().permissions();
    let mut firm = usual.clone();
    firm.set_readonly(true);
    fs::set_permissions(&file, firm).unwrap();
    fs::set_permissions(&file, usual).unwrap();
    sleep(LONGER_THAN_A_REPORT);
    assert_eq!(at(), 3.0, "nothing in the file has changed");
    assert!(!p.0.join("cache/dev/change.json").exists());

    let mut m = RawMesh::load(&file).unwrap();
    m.vertices.iter_mut().for_each(|v| v.pos[1] *= 1.5);
    m.save(&file).unwrap();
    let out = p.command(env!("CARGO_BIN_EXE_skald")).arg("change").output().unwrap();
    let change: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&change["id"], &change["errors"]), (&json!(1), &json!([])), "{change}");
    assert_eq!(at(), begun, "the scene has started again");
    p.works("quit");
    dev.until("the end", || !p.0.join("cache/dev.json").exists());
}
