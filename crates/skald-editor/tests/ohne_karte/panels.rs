//! Material und Zeiten, bedient wie von Hand.
use super::Hand;
use skald_editor::{egui::PointerButton, profile::Frame, skald_edit::json};

#[test]
fn a_material_gets_layers_and_conditions() {
    let mut h = Hand::new();
    h.shell.ed.open_material("stone");
    h.frames(6);
    h.picture("material");
    let p = &mut h.shell.ed.docs.p;
    let id = p.table("materials.toml", "stone").unwrap();
    let before = p.text("materials.toml").unwrap();
    let n = p.steps().1;
    p.insert_table(id, "layers", 0, json!({ "a": { "set": "moss" } })).unwrap();
    p.insert_table(id, "layers", 1, json!({ "a": { "set": "earth" }, "where": [{ "by": "slope" }] })).unwrap();
    p.insert_item(id, "layers.0.where", 0, json!({ "by": "ground", "from": 1, "to": 0 })).unwrap();
    p.set(id, "layers.1.where.0.from", json!(0.3)).unwrap();
    p.move_item(id, "layers", 1, 0).unwrap();
    let l = p.get(id, "layers").unwrap();
    assert_eq!((&l[0]["a"]["set"], &l[0]["where"][0]["from"]), (&json!("earth"), &json!(0.3)));
    assert_eq!((&l[1]["a"]["set"], &l[1]["where"][0]["by"]), (&json!("moss"), &json!("ground")));
    assert!(p.text("materials.toml").unwrap().contains("[[stone.layers]]"));
    p.unset(id, "layers.0").unwrap();
    assert_eq!(p.get(id, "layers").unwrap()[0]["a"]["set"], json!("moss"));
    h.frames(4);
    h.picture("material_lagen");
    while h.shell.ed.docs.p.steps().1 > n {
        h.shell.ed.docs.p.undo();
    }
    assert_eq!(h.shell.ed.docs.p.text("materials.toml").unwrap(), before);
}
#[test]
fn a_new_material_opens_at_once() {
    let mut h = Hand::new();
    h.shell.ed.run("material.new");
    h.frames(4);
    h.write("Old Copper");
    h.key("Enter");
    h.frames(4);
    assert_eq!(h.shell.ed.material.name, "old_copper");
    assert!(h.shell.ed.docs.p.table("materials.toml", "old_copper").is_some());
}
#[test]
fn the_profiler_shows_the_slow_frame() {
    let mut h = Hand::new();
    h.shell.ed.show.push("profile".into());
    h.frames(4);
    assert!(h.shell.ed.profile.wants());
    for i in 0..300 {
        let slow = i == 200;
        let part = |name: &str, depth: u8, ms: f32| skald_editor::profile::Part { name: name.into(), depth, ms };
        let cpu =
            vec![part("game", 0, 6.0), part("physics", 1, 2.0), part("scripts", 1, if slow { 30.0 } else { 1.0 })];
        let gpu = vec![part("shadows", 0, 3.0), part("light", 0, 5.0)];
        let ms = if slow { 41.0 } else { 14.0 };
        h.shell.ed.profile.push(Frame { ms, cpu, gpu, gpu_ms: 8.0, ..Default::default() });
    }
    h.frames(4);
    h.picture("zeiten");
    assert!(h.sees("scripts") && h.sees("shadows"));
    let at = h.at("scripts");
    h.click_at(at, PointerButton::Primary);
    h.picture("zeiten_gewaehlt");
}
