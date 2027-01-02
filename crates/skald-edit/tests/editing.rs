mod support;

use skald_edit::{Item, Project, ThingKind, json};
use support::{Place, world};

const SCENE: &str = "# Das Tal
height = \"\"

[env]
fog = 0.01 # dünn

# ---------- Dorf

# Der Held
[[entity]]
name = \"held\"
model = \"mann\"
pos = [0, 0, 5]   # am Tor
glow = 1.0

[[entity]]
name = \"lamp\"
model = \"lamp\"
light = { power = 3, range = 8 }

[[light]]
name = \"moon\"
pos = [0, 9, 0]
";
const ROCKS: &str = "[[place]]
model = \"rock\"
tags = [\"rock\"]
rows = \"\"\"
1 0 0   90
2 0 0   0 0 0 2   # groß
3 0 0
\"\"\"
";
fn valley(name: &str) -> (Place, Project) {
    let g = Place::new(name, &[("scenes/valley.toml", SCENE), ("scenes/valley/rocks.toml", ROCKS)]);
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    (g, p)
}

#[test]
fn nothing_changes_without_a_change() {
    let (g, mut p) = valley("nothing");
    assert_eq!(p.scene_files("valley"), ["scenes/valley.toml", "scenes/valley/rocks.toml"]);
    assert_eq!((p.text("scenes/valley.toml").unwrap(), p.is_dirty()), (SCENE.into(), false));
    assert!(p.save().unwrap().files.is_empty());
    let held = p.find("valley", "held").unwrap();
    let i = p.info(held).unwrap();
    assert_eq!((i.line, i.name.as_str(), i.label.as_str(), i.key.as_str()), (10, "held", "held", "entity"));
    p.set(held, "pos", json!([0, 0, 5])).unwrap();
    assert!(!p.is_dirty() && p.steps().0.is_empty());
    drop(g);
}
#[test]
fn rows_of_pictures_are_called_like_the_picture() {
    let hills = "[[place]]\nsprite = { image = \"hills\", layer = \"far\" }\nrows = \"\"\"\n30 -6\n\"\"\"\n";
    let g = Place::new("pictures", &[("scenes/meadow.toml", hills)]);
    let mut p = Project::new(g.game());
    p.open_scene("meadow").unwrap();
    let all = p.list("scenes/meadow.toml");
    assert!(all.iter().any(|i| (i.key.as_str(), i.label.as_str()) == ("place", "hills")), "{all:?}");
}
#[test]
fn a_value_is_one_line_and_one_step() {
    let (g, mut p) = valley("value");
    let (held, lamp) = (p.find("valley", "held").unwrap(), p.find("valley", "lamp").unwrap());
    p.set(held, "pos", json!([0.5f32, 0, 5])).unwrap();
    p.set(held, "glow", json!(0)).unwrap();
    p.set(lamp, "light.power", json!(10)).unwrap();
    let want =
        SCENE.replace("[0, 0, 5]", "[0.5, 0, 5]").replace("glow = 1.0\n", "").replace("power = 3,", "power = 10,");
    assert_eq!(p.text("scenes/valley.toml").unwrap(), want);
    assert_eq!(p.value(lamp, "light.power").and_then(|v| v.as_f64()), Some(10.0));
    assert_eq!(p.save().unwrap().files, ["scenes/valley.toml"]);
    assert_eq!(g.read("scenes/valley.toml"), want);
    assert_eq!(p.undo().unwrap(), "Set light.power");
    p.undo();
    p.undo();
    assert_eq!(p.text("scenes/valley.toml").unwrap(), SCENE);
    assert!(p.undo().is_none() && p.is_dirty());
    (0..3).for_each(|_| drop(p.redo()));
    assert!(!p.is_dirty());
}
#[test]
fn dragging_is_one_step_and_errors_leave_nothing() {
    let (_g, mut p) = valley("ziehen");
    let held = p.find("valley", "held").unwrap();
    p.begin("Drag");
    (0..100).for_each(|i| p.set(held, "pos", json!([i, 0, 0])).unwrap());
    p.commit();
    assert_eq!(p.steps(), (vec![("Drag", false)], 1));
    let r: anyhow::Result<()> = p.transact("Oops", |p| {
        p.set(held, "pos", json!([7, 7, 7]))?;
        anyhow::bail!("no")
    });
    assert!(r.is_err());
    assert_eq!(p.get(held, "pos"), Some(json!([99, 0, 0])));
    p.begin("Drag");
    p.set(held, "pos", json!([1, 1, 1])).unwrap();
    p.cancel();
    assert_eq!(p.get(held, "pos"), Some(json!([99, 0, 0])));
    let c = p.take_changes();
    assert!(c.changed.contains(&held) && c.added.is_empty() && c.removed.is_empty());
}
#[test]
fn things_come_go_and_move() {
    let (g, mut p) = valley("things");
    let (main, part) = ("scenes/valley.toml", "scenes/valley/rocks.toml");
    let held = p.find("valley", "held").unwrap();
    let id =
        p.add(main, ThingKind::Entity, json!({"model": "house", "pos": [1, 2, 3], "scale": 1}), Some(held)).unwrap();
    let t = p.text(main).unwrap();
    assert!(
        t.contains("glow = 1.0\n\n[[entity]]\nmodel = \"house\"\npos = [1, 2, 3]\n\n[[entity]]\nname = \"lamp\""),
        "{t}"
    );
    let two = p.duplicate(&[held.into()]).unwrap()[0].thing;
    assert_eq!(p.info(two).unwrap().name, "held_2");
    p.move_to(&[id, two], part, None).unwrap();
    assert_eq!(p.things(part).len(), 4);
    assert_eq!(p.info(two).unwrap().file, part);
    p.set_group(&[id, two], "village/house").unwrap();
    assert_eq!(p.info(id).unwrap().group, "village/house");
    p.save().unwrap();
    let n = world(&g.assets(), "valley").len();
    assert_eq!(n, 8);
    p.delete(&[id.into(), two.into()]).unwrap();
    assert_eq!(p.text(main).unwrap(), SCENE);
    p.delete(&[held.into()]).unwrap();
    let t = p.text(main).unwrap();
    assert!(t.contains("# ---------- Dorf") && !t.contains("Der Held"));
    let env = p.table(main, "env").unwrap();
    assert!(p.move_to(&[env], part, None).unwrap_err().to_string().contains("main file"));
}
#[test]
fn a_copy_leaves_the_heading_of_its_section_behind() {
    let near = "# holds the door\n[[entity]]\nname = \"post\"   # oak\nmodel = \"post\"\n";
    let text = format!("[env]\nfog = 0.1\n\n# ---------- Gate\n{near}\n[[entity]]\nmodel = \"rock\"\n");
    let g = Place::new("heading", &[("scenes/gate.toml", text.as_str())]);
    let mut p = Project::new(g.game());
    p.open_scene("gate").unwrap();
    let post = p.find("gate", "post").unwrap();
    p.duplicate(&[post.into()]).unwrap();
    let two = near.replace("\"post\"   #", "\"post_2\"   #");
    assert_eq!(p.text("scenes/gate.toml").unwrap(), text.replace(near, &format!("{near}\n{two}")));
    p.undo();
    assert_eq!(p.text("scenes/gate.toml").unwrap(), text);
}
#[test]
fn rows_are_things_too() {
    let (g, mut p) = valley("rows");
    let part = "scenes/valley/rocks.toml";
    let id = p.things(part)[1];
    let rows = p.rows(id);
    let at = |i: usize| Item::row(id, rows[i]);
    assert_eq!((p.line(at(1)), p.get(at(1), "scale"), p.get(at(0), "scale")), (Some(6), Some(json!(2)), None));
    p.set(at(1), "pos", json!([2, 5, 0])).unwrap();
    p.set(at(2), "pos.1", json!(4)).unwrap();
    p.set(at(0), "rot", json!([90, 0, 0])).unwrap();
    let want = ROCKS.replace("2 0 0   0 0 0 2   # groß", "2 5 0 0 0 0 2  # groß").replace("3 0 0", "3 4 0");
    assert_eq!(p.text(part).unwrap(), want);
    p.set(at(0), "glow", json!(3)).unwrap();
    assert_eq!(p.get(at(2), "glow"), Some(json!(0)));
    assert_eq!(p.value(at(1), "scale"), Some(json!(2)));
    p.set(at(0), "scale", json!([1, 2, 1])).unwrap();
    assert_eq!((p.get(at(0), "scale"), p.get(at(1), "scale")), (Some(json!([1, 2, 1])), Some(json!([2, 2, 2]))));
    let e = p.detach(at(1)).unwrap();
    assert_eq!(
        (p.get(e, "pos"), p.get(e, "model"), p.rows(id).len()),
        (Some(json!([2, 5, 0])), Some(json!("rock")), 2)
    );
    let new = p.add_rows(id, None, &[vec![json!(9), json!(0), json!(9)]]).unwrap();
    assert_eq!(p.get(Item::row(id, new[0]), "pos"), Some(json!([9, 0, 9])));
    p.save().unwrap();
    assert_eq!(world(&g.assets(), "valley").len(), 7);
    let all: Vec<Item> = p.rows(id).into_iter().map(|r| Item::row(id, r)).collect();
    p.delete(&all).unwrap();
    assert!(!p.exists(id));
}
#[test]
fn someone_else_writes_too() {
    let (g, mut p) = valley("others");
    let (held, lamp) = (p.find("valley", "held").unwrap(), p.find("valley", "lamp").unwrap());
    g.write("scenes/valley.toml", &SCENE.replace("power = 3", "power = 4"));
    let r = p.refresh().unwrap();
    assert_eq!((r.files, r.conflicts.len()), (vec!["scenes/valley.toml".into()], 0));
    assert_eq!((p.get(lamp, "light.power"), p.is_dirty()), (Some(json!(4)), false));
    p.set(held, "pos", json!([1, 1, 1])).unwrap();
    let theirs = SCENE.replace("glow = 1.0", "glow = 7") + "\n[[entity]]\nname = \"fresh\"\nmodel = \"x\"\n";
    let theirs = theirs.replace("[[light]]\nname = \"moon\"\npos = [0, 9, 0]\n", "");
    g.write("scenes/valley.toml", &theirs);
    let r = p.refresh().unwrap();
    assert!(r.conflicts.is_empty(), "{r:?}");
    assert_eq!((p.get(held, "pos"), p.get(held, "glow")), (Some(json!([1, 1, 1])), Some(json!(7))));
    assert!(p.find("valley", "fresh").is_some() && p.find("valley", "moon").is_none());
    p.set(held, "glow", json!(5)).unwrap();
    g.write("scenes/valley.toml", &theirs.replace("glow = 7", "glow = 8"));
    let s = p.save().unwrap();
    assert_eq!((s.files.len(), s.blocked.len(), s.blocked[0].keys.clone()), (0, 1, vec!["glow".to_string()]));
    p.settle(held, false).unwrap();
    assert_eq!(p.save().unwrap().files, ["scenes/valley.toml"]);
    assert!(g.read("scenes/valley.toml").contains("glow = 5"));
    g.write("scenes/valley/new.toml", "[[light]]\npos = [1, 1, 1]\n");
    g.write("scenes/valley/rocks.toml", "[[place]\n");
    let r = p.refresh().unwrap();
    assert_eq!((r.files, r.errors.len()), (vec!["scenes/valley/new.toml".into()], 1));
    assert_eq!(p.scene_files("valley").len(), 3);
}
#[test]
fn rows_of_two_people_come_together() {
    let (g, mut p) = valley("rows_others");
    let part = "scenes/valley/rocks.toml";
    let id = p.things(part)[1];
    let rows = p.rows(id);
    p.set(Item::row(id, rows[0]), "pos", json!([1, 9, 0])).unwrap();
    g.write(part, &ROCKS.replace("3 0 0\n", "3 0 1\n4 4 4\n"));
    assert!(p.refresh().unwrap().conflicts.is_empty());
    let all: Vec<_> = p.rows(id).iter().map(|r| p.get(Item::row(id, *r), "pos").unwrap()).collect();
    assert_eq!(all, [json!([1, 9, 0]), json!([2, 0, 0]), json!([3, 0, 1]), json!([4, 4, 4])]);
}
#[test]
fn a_crash_loses_nothing() {
    let (g, mut p) = valley("crash");
    let side = g.0.join("side.json");
    let held = p.find("valley", "held").unwrap();
    p.set(held, "pos", json!([3, 3, 3])).unwrap();
    p.autosave(&side).unwrap();
    g.write("scenes/valley.toml", &SCENE.replace("glow = 1.0", "glow = 7"));
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    assert_eq!(p.restore(&side).unwrap(), ["scenes/valley.toml"]);
    let held = p.find("valley", "held").unwrap();
    assert_eq!((p.get(held, "pos"), p.get(held, "glow")), (Some(json!([3, 3, 3])), Some(json!(7))));
    p.undo();
    assert_eq!(p.get(held, "pos"), Some(json!([0, 0, 5])));
}
#[test]
fn comments_of_someone_else_stay() {
    let (g, mut p) = valley("comments");
    let main = "scenes/valley.toml";
    let held = p.find("valley", "held").unwrap();
    p.set(held, "pos", json!([1, 1, 1])).unwrap();
    g.write(main, &SCENE.replace("# Der Held", "# Der Held, wie ihn alle kennen").replace("1.0", "7 # hell"));
    assert!(p.refresh().unwrap().conflicts.is_empty());
    let t = p.text(main).unwrap();
    assert!(t.contains("wie ihn alle kennen\n[[entity]]") && t.contains("glow = 7 # hell"), "{t}");
    assert!(t.contains("pos = [1, 1, 1]   # am Tor"), "{t}");
}
#[test]
fn a_file_that_comes_back_is_open_again() {
    let (g, mut p) = valley("wieder");
    std::fs::remove_file(g.game().join("scenes/valley.toml")).unwrap();
    p.refresh().unwrap();
    assert!(p.find("valley", "held").is_none());
    g.write("scenes/valley.toml", SCENE);
    p.refresh().unwrap();
    assert!(p.find("valley", "held").is_some() && !p.is_dirty());
}
#[test]
fn redo_during_a_drag_keeps_the_drag() {
    let (_g, mut p) = valley("mitten");
    let held = p.find("valley", "held").unwrap();
    p.set(held, "glow", json!(2)).unwrap();
    p.undo();
    p.begin("Drag");
    p.set(held, "pos", json!([9, 9, 9])).unwrap();
    assert!(p.redo().is_none());
    assert_eq!((p.get(held, "pos"), p.steps().1), (Some(json!([9, 9, 9])), 1));
}
