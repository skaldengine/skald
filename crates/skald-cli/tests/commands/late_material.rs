use super::{Project, playing::without_a_card};
use serde_json::{Value, json};
use skald_asset::RawMesh;
use std::fs;

const TOP: &str = "\n[[entity]]\nname = \"statue\"\nmodel = \"statue\"\npos = [1, 0, 1]\n";
const GLAZE: &str = "a = { set = \"paint\", size = 1.0 }\n";

fn statue(p: &Project, material: &str) {
    let mut m = RawMesh::load(&p.0.join("models/cube.skraw")).unwrap();
    m.materials.iter_mut().for_each(|n| *n = material.into());
    m.save(&p.0.join("models/statue.skraw")).unwrap();
}
fn add(p: &Project, file: &str, text: &str) {
    fs::write(p.0.join(file), p.read(file) + text).unwrap();
}
fn told(p: &Project, last: &mut u64) -> String {
    let out = p.command(env!("CARGO_BIN_EXE_skald")).arg("change").output().unwrap();
    let c: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(out.status.success(), c["errors"] == json!([]), "{c}");
    let id = c["id"].as_u64().unwrap();
    assert!(id > *last, "nothing was read: {c}");
    *last = id;
    c["errors"].to_string()
}

#[test]
fn a_model_that_comes_before_its_material_does_not_end_the_dev_mode() {
    let p = Project::cellar("late_material");
    let mut dev = without_a_card(&p);
    let mut last = 0;
    let there = |p: &Project| p.works("query statue")["entities"].as_array().is_some_and(|a| !a.is_empty());
    let goes_on = |p: &Project| {
        let answer = p.works("step --frames 3");
        assert_eq!(p.works("state")["error"], Value::Null, "{answer}");
    };
    goes_on(&p);

    statue(&p, "glaze");
    add(&p, "scenes/start.toml", TOP);
    let why = told(&p, &mut last);
    assert!(why.contains("mesh 'statue' needs material 'glaze'"), "{why}");
    goes_on(&p);
    assert_eq!(p.works("query crate")["entities"].as_array().unwrap().len(), 1);
    let check = p.skald("check").unwrap_err();
    assert!(check.contains("Model 'statue' needs material 'glaze'"), "{check}");

    add(&p, "materials.toml", &format!("[glaze]\n{GLAZE}"));
    assert_eq!(told(&p, &mut last), "[]");
    assert!(there(&p));
    goes_on(&p);

    statue(&p, "bronze");
    let why = told(&p, &mut last);
    assert!(why.contains("mesh 'statue' needs material 'bronze'"), "{why}");
    goes_on(&p);
    add(&p, "materials.toml", &format!("[bronze]\n{GLAZE}"));
    assert_eq!(told(&p, &mut last), "[]");
    assert!(there(&p));
    goes_on(&p);
    p.works("quit");
    dev.until("the end", || !p.0.join("cache/dev.json").exists());
}
