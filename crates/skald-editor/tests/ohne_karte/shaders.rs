//! Shader schreiben und benutzen, bedient wie von Hand. Ohne Karte gibt es kein Bild, alles andere schon.
use super::Hand;
use skald_editor::skald_edit::json;

fn make(h: &mut Hand, name: &str) {
    h.shell.ed.run("shader.new");
    h.frames(4);
    h.write(name);
    h.key("Enter");
    h.frames(6);
}
#[test]
fn a_new_shader_becomes_a_material_and_undo_takes_it_back() {
    let mut h = Hand::new();
    make(&mut h, "Old Ice");
    assert_eq!(h.shell.ed.shaders.name, "old_ice");
    assert!(h.sees("shaders/old_ice.slang") && h.sees("amount") && h.sees("Surfaces"));
    h.picture("shader");
    h.click("Use it");
    h.click("As a new material");
    h.frames(4);
    let p = &mut h.shell.ed.docs.p;
    let id = p.table("materials.toml", "old_ice").expect("the material is in the file");
    assert_eq!(p.get(id, "shader"), Some(json!("old_ice")));
    assert_eq!(h.shell.ed.material.name, "old_ice");
    h.shell.ed.docs.p.undo();
    h.shell.ed.docs.p.undo();
    h.frames(4);
    assert!(!h.shell.ed.docs.p.has("shaders/old_ice.slang") && h.shell.ed.shaders.name.is_empty());
}
#[test]
fn a_mistake_is_shown_at_its_line() {
    let mut h = Hand::new();
    make(&mut h, "old_ice");
    let file = "shaders/old_ice.slang";
    let good = h.shell.ed.docs.p.text(file).unwrap();
    let bad = good.replace("Point p, Values v", "Point p");
    let line = bad.lines().position(|l| l.starts_with("void surface")).unwrap() + 1;
    h.shell.ed.docs.p.set_text(file, &bad).unwrap();
    h.frames(6);
    assert!(h.sees(&format!("line {line}: this function has to be")));
    // Seine Werte bleiben stehen, bis er wieder taugt
    assert!(h.sees("amount"));
    h.shell.ed.docs.p.set_text(file, &good).unwrap();
    h.frames(6);
    assert!(!h.sees("this function has to be"));
}
#[test]
fn nodes_write_the_text_beside_them() {
    let mut h = Hand::new();
    let (text, nodes) = ("shaders/moss.slang", "shaders/moss.nodes.toml");
    let p = &mut h.shell.ed.docs.p;
    p.create(text).unwrap();
    p.create(nodes).unwrap();
    p.set_text(text, "void surface(inout Surface s, Point p) { s.rough = 1; }\n").unwrap();
    let start = "[[node]]\nname = \"end\"\nkind = \"surface\"\nrough = \"grain\"\n\n\
                 [[node]]\nname = \"grain\"\nkind = \"noise\"\nscale = 7\n";
    p.set_text(nodes, start).unwrap();
    assert!(h.shell.ed.open_shader(text, None));
    h.frames(8);
    assert!(h.sees("The text was changed by hand") && h.sees("No node is chosen"));
    h.picture("knoten");
    h.click("Write it now");
    h.frames(6);
    let now = h.shell.ed.docs.p.text(text).unwrap();
    assert!(now.contains("float n_grain = noise(p.local * 7);"), "{now}");
    assert!(!h.sees("The text was changed by hand"));
    h.click("Text");
    h.frames(4);
    assert!(h.sees("n_grain") && !h.sees("Add a node"));
}
