use super::Hand;
use skald_core::{
    files::Workspace,
    scene::object::{Owner, Want, look, own},
    script::declared,
};
use skald_edit::{Item, json};
use skald_editor::{Editor, elements::Elements};
use std::path::{Path, PathBuf};

const DRIVER: &str = include_str!("../../../skald-scene/tests/objects/game/scripts/components/driver.luau");

struct Place(PathBuf);
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn street(name: &str, files: &[(&str, &str)]) -> (Place, Hand) {
    let place = Place(std::env::temp_dir().join(format!("skald-objects-{}-{name}", std::process::id())));
    std::fs::remove_dir_all(&place.0).ok();
    for (file, text) in [("game.toml", "title = \"Street\"\nstart = \"street\"\n")].iter().chain(files) {
        let path = place.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let mut ed = Editor::new(Workspace::shared(&root, &place.0), place.0.to_str().unwrap());
    ed.docs.apart();
    let driver = declared("driver", Owner::Game, "scripts/components/driver.luau", DRIVER).unwrap();
    ed.docs.p.components.add(driver).unwrap();
    ed.docs.open("street").unwrap();
    (place, Hand::with(ed))
}
fn pick(h: &mut Hand, path: &str) -> Item {
    let p = &h.shell.ed.docs.p;
    let all = p.objects("scenes/street.toml").unwrap();
    let item = p.object_item(&all, all.at(path).unwrap()).unwrap();
    h.shell.ed.select.only(item);
    h.frames(4);
    item
}
fn panel(h: &Hand, name: &str) -> Elements {
    h.shell.elements().part(name)
}
fn plain(name: &str) -> String {
    let text = name.replace('_', " ");
    text[..1].to_uppercase() + &text[1..]
}

#[test]
fn every_component_shows_all_its_fields() {
    let (_place, mut h) = street("all", &[("scenes/street.toml", "[[object]]\nname = \"one\"\n")]);
    let one = pick(&mut h, "one");
    let all: Vec<_> = h.shell.ed.docs.p.components.iter().cloned().collect();
    assert!(all.len() > 20);
    for component in all {
        let must = component.fields.iter().filter(|f| f.must).map(|f| {
            let value = match &f.want {
                Want::Number => json!(2),
                Want::Choice(words) => json!(words[0]),
                _ => json!("something"),
            };
            (f.name.clone(), value)
        });
        let with: serde_json::Map<_, _> = must.collect();
        let add = json!({ "name": component.name, "with": with });
        assert!(h.shell.ed.act_on("component.add", &[one], add).is_some(), "{}", component.name);
        h.frames(3);
        let seen = panel(&h, "Inspector");
        let title = plain(&component.name);
        assert_eq!(seen.all(&title, Some("section")).len(), 1, "{title}");
        for field in &component.fields {
            assert!(!seen.all(&plain(&field.name), None).is_empty(), "{title}: {}", field.name);
        }
        let gone = json!({ "name": component.name });
        assert!(h.shell.ed.act_on("component.remove", &[one], gone).is_some(), "{title}");
    }
    h.frames(3);
    let seen = panel(&h, "Inspector");
    for field in own().fields.iter().filter(|f| f.name != "active") {
        let (name, shut) = (plain(&field.name), ["visible", "tags", "save"].contains(&field.name.as_str()));
        assert_eq!(seen.all(&name, None).is_empty(), shut, "{name}");
    }
    assert!(look().fields.len() > 8);
}
#[test]
fn several_objects_keep_what_they_do_not_share() {
    let text = "[[object]]\nname = \"a\"\nmodel = \"crate\"\nbody = 2\n\n\
        [[object]]\nname = \"b\"\nmodel = \"crate\"\nbody = 5\nlight = true\n";
    let (_place, mut h) = street("several", &[("scenes/street.toml", text)]);
    let (a, b) = (pick(&mut h, "a"), pick(&mut h, "b"));
    h.shell.ed.select.set([a, b]);
    h.frames(4);
    let seen = panel(&h, "Inspector");
    assert_eq!(seen.all("Body", Some("section")).len(), 1);
    assert!(seen.all("Light", Some("section")).is_empty());
    assert!(!seen.all("Only some of them have: light", None).is_empty());
}
#[test]
fn a_part_shows_what_its_prefab_says() {
    let car = "[[object]]\nname = \"lamp\"\nlight = { power = 160 }\n";
    let text = "[[object]]\nname = \"taxi\"\nprefab = \"car\"\nset.\"lamp\".light.power = 90\n";
    let (_place, mut h) = street("part", &[("prefabs/car.toml", car), ("scenes/street.toml", text)]);
    let lamp = pick(&mut h, "taxi/lamp");
    let seen = panel(&h, "Inspector");
    assert!(!seen.all("Reset Power", Some("button")).is_empty());
    assert!(!seen.all("1 difference", None).is_empty());
    assert!(!seen.all("in taxi (car)", None).is_empty());
    h.click("Take all back");
    assert_eq!(h.shell.ed.docs.p.value(lamp, "light.power"), Some(json!(160)));
    assert!(panel(&h, "Inspector").all("1 difference", None).is_empty());
    h.key("Ctrl+Z");
    assert_eq!(h.shell.ed.docs.p.value(lamp, "light.power"), Some(json!(90)));
    h.click("Apply all");
    assert_eq!(h.shell.ed.docs.p.value(lamp, "light.power"), Some(json!(90)));
    assert!(h.shell.ed.docs.p.text("prefabs/car.toml").unwrap().contains("90"));
}
#[test]
fn the_tree_draws_only_the_rows_that_are_seen() {
    let mut text = String::new();
    for i in 0..2500 {
        text += &format!("[[object]]\nname = \"tree_{i}\"\npos = [{i}, 0, 0]\n\n");
        text += &format!("[[object]]\nname = \"tree_{i}/crown\"\npos = [0, 4, 0]\n\n");
    }
    let (_place, mut h) = street("many", &[("scenes/street.toml", &text)]);
    h.frames(4);
    let rows = |h: &Hand| panel(h, "Outline").0.iter().filter(|e| e.kind == "row").count();
    let height = h.size[1] as f32 / h.scale;
    let most = (height / skald_editor::theme::ROW) as usize + 2;
    assert!((10..=most).contains(&rows(&h)), "{} of {most}", rows(&h));
    pick(&mut h, "tree_2400/crown");
    let seen = panel(&h, "Outline");
    assert_eq!(seen.all("crown", Some("row")).len(), 1);
    assert!(!seen.all("tree_2400", Some("row")).is_empty() && rows(&h) <= most);
}
