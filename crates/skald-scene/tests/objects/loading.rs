use crate::{folder, known};
use glam::Vec3;
use serde_json::{Value, json};
use skald_scene::{
    SceneDesc, ThingKind,
    object::{Components, Known},
};
use std::{io::Write, time::Instant};

fn load(files: &[(&str, &str)]) -> Result<SceneDesc, String> {
    let files = files.iter().map(|(name, text)| (name.to_string(), text.to_string())).collect();
    SceneDesc::load(&folder(files), "x").map_err(|e| format!("{e:#}"))
}
fn x(text: &str) -> SceneDesc {
    load(&[("scenes/x.toml", text)]).unwrap()
}
fn place(s: &SceneDesc, name: &str) -> usize {
    s.entity.iter().position(|e| e.name == name).unwrap_or_else(|| panic!("there is no '{name}'"))
}

#[test]
fn a_child_knows_its_parent_its_place_and_its_hand() {
    let s = x(r#"
[[object]]
name = "guard"
character = "guard"
pos = [4, 0, 0]
[[object]]
name = "guard/sword"
model = "sword"
at = "hand_r"
pos = [0, 0.1, 0]
[[object]]
name = "guard/sign"
pos = [0, 2, 0]
active = false
"#);
    let (guard, sword, sign) = (place(&s, "guard"), place(&s, "guard/sword"), place(&s, "guard/sign"));
    assert!(s.entity[guard].hang.is_none());
    let hang = s.entity[sword].hang.as_ref().unwrap();
    assert_eq!((hang.parent, hang.socket.as_deref(), hang.local.pos.y), (Some(guard), Some("hand_r"), 0.1));
    let hang = s.entity[sign].hang.as_ref().unwrap();
    assert_eq!((hang.parent, hang.active, s.entity[sign].pos), (Some(guard), false, Vec3::new(4.0, 2.0, 0.0)));
}

#[test]
fn copies_of_a_prefab_hang_below_their_own_root() {
    let post = "[[object]]\nname = \"pole\"\nmodel = \"pole\"\n[[object]]\nname = \"pole/lamp\"\nlight = true\n";
    let new =
        "[[object]]\nmodel = \"rock\"\n[[place]]\nprefab = \"post\"\nname = \"p\"\nrows = '''\n1 0 0\n2 0 0\n'''\n";
    let old = new.replace("object", "entity").replace("place", "prefab");
    for scene in [new, &old] {
        let s = load(&[("scenes/x.toml", scene), ("prefabs/post.toml", post)]).unwrap();
        for copy in ["p1", "p2"] {
            let [root, pole, lamp] = ["", "/pole", "/pole/lamp"].map(|n| place(&s, &format!("{copy}{n}")));
            let above = |i: usize| s.entity[i].hang.as_ref().and_then(|h| h.parent);
            assert_eq!((above(root), above(pole), above(lamp)), (None, Some(root), Some(pole)), "{scene}");
        }
        assert!(s.prefabs.contains_key("post"));
    }
}

#[test]
fn an_object_remembers_the_line_it_comes_from() {
    let post = "[[object]]\nname = \"lamp\"\nlight = true\n";
    let scene = "[env]\nfog = 0.1\n[[object]]\nmodel = \"rock\"\n[[object]]\nname = \"p\"\nprefab = \"post\"\n";
    let s = load(&[("scenes/x.toml", scene), ("prefabs/post.toml", post)]).unwrap();
    assert_eq!(s.env.fog, 0.1);
    let origin = s.entity[place(&s, "p/lamp")].origin.clone().unwrap();
    assert_eq!((&*origin.file, origin.line, origin.kind), ("prefabs/post.toml", 1, ThingKind::Object));
    let outer = origin.root();
    assert_eq!((&*outer.file, outer.line, outer.nr), ("scenes/x.toml", 5, 1));
}

#[test]
fn a_file_that_fits_both_forms_follows_the_others() {
    let rows = "[[place]]\nmodel = \"rock\"\nrows = \"1 2 3\"\n";
    let s = load(&[("scenes/x.toml", "[[object]]\nmodel = \"rock\"\n"), ("scenes/x/more.toml", rows)]).unwrap();
    assert_eq!((s.entity.len(), s.place.len()), (1, 1));
    let mixed = load(&[("scenes/x.toml", "[[object]]\n[[entity]]\nmodel = \"rock\"\n")]).unwrap_err();
    assert!(mixed.contains("scenes/x.toml:2: [[entity]] is the old form"), "{mixed}");
}

#[test]
fn a_sound_sits_on_its_object() {
    let s =
        x("[[object]]\nname = \"mill\"\nsound = { sound = \"synth:wind\", vol = 0.5 }\n[[object]]\nsound = \"bell\"\n");
    let sounds: Vec<_> = s.entity.iter().filter_map(|e| e.sound.as_ref()).map(|d| (d.sound.as_str(), d.vol)).collect();
    assert_eq!(sounds, [("synth:wind", 0.5), ("bell", 1.0)]);
}

#[test]
fn a_component_that_is_switched_off_is_not_there() {
    let s = x("[[object]]\nmodel = \"lamp\"\nlight = { power = 3, active = false }\n");
    assert!(s.entity[0].light.is_none() && s.entity[0].model == "lamp");
    assert_eq!(Value::Object(s.entity[0].components.clone()), json!({ "light": { "power": 3, "active": false } }));
}

#[test]
fn what_scripts_need_of_an_object_arrives_as_it_was_written() {
    let s = x("[[object]]\nname = \"car\"\nbody = 9\ncollider.shape = \"box\"\nvehicle = true\n\
               door = { near = 2, active = false }\npart_light.on = true\nspin = 3\n\
               [[object]]\nname = \"car/wheel\"\nwheel.radius = 0.5\n\
               [[object]]\nname = \"car/view\"\ncamera.fov = 58\n");
    let told = |i: usize| Value::Object(s.entity[i].components.clone());
    let own = json!({ "door": { "near": 2, "active": false }, "part_light": { "on": true }, "spin": 3 });
    assert_eq!(told(0), own);
    assert_eq!(told(1), json!({ "wheel": { "radius": 0.5 } }));
    assert_eq!(told(2), json!({ "camera": { "fov": 58 } }));
    assert!(s.entity.iter().all(|e| e.parts.is_empty()) && s.vehicle[0].wheel[0].on == "car/wheel");
}

#[test]
fn mistakes_between_two_files_name_the_place_too() {
    let says = |text: &str, prefab: &str| load(&[("scenes/x.toml", text), ("prefabs/p.toml", prefab)]).unwrap_err();
    let socket = says("[[object]]\nname = \"sword\"\nat = \"hand_r\"\n", "");
    assert!(socket.contains("at needs a figure above it"), "{socket}");
    let rows = says("[[place]]\nprefab = \"p\"\npos = [1, 0, 0]\nrows = \"1 2 3\"\n", "[root]\n");
    assert!(rows.contains("scenes/x.toml:3: write either pos or rows, not both"), "{rows}");
    let old = "[[entity]]\nname = \"a\"\nmodel = \"rock\"\n";
    let set = says("[[object]]\nprefab = \"p\"\nset.a.glow = 3\n", old);
    assert!(set.contains("'p' is still in the old form, so set and without cannot reach into it"), "{set}");
    let new = "[[object]]\nname = \"a\"\nmodel = \"rock\"\n";
    let set = says("[[prefab]]\nprefab = \"p\"\nset.a.glow = 3\n", new);
    assert!(set.contains("prefabs/p.toml is in the new form"), "{set}");
    let camera = says("[[object]]\nname = \"a\"\n[[place]]\ncamera = true\nrows = \"1 2 3\"\n", "[root]\n");
    assert!(camera.contains("a [[place]] cannot have 'camera'"), "{camera}");
}

#[test]
fn a_component_that_does_not_load_is_a_warning_of_the_scene() {
    let mut a = folder(vec![("scenes/x.toml".into(), "[[object]]\ndriver = true\n".into())]);
    let failed = vec!["scripts/components/door.luau: line 3".to_string()];
    Known { all: known(), failed: failed.clone() }.tell(&mut a);
    let s = SceneDesc::load(&a, "x").unwrap();
    assert_eq!(s.warnings[..1], failed);
    assert!(s.entity[0].components.contains_key("driver"));
    Known { all: Components::engine(), failed }.tell(&mut a);
    let e = format!("{:#}", SceneDesc::load(&a, "x").unwrap_err());
    assert!(e.contains("an object has no key 'driver'") && e.contains("do not load: scripts/components/door"), "{e}");
}

#[test]
fn what_does_nothing_yet_says_so_once() {
    let text = "[[object]]\nname = \"a\"\ndriver = true\n[[object]]\nname = \"b\"\ndriver = true\ncamera = true\n\
                [[object]]\nname = \"c\"\nwheel = true\nlight.power = 3\n";
    let s = load(&[("scenes/x.toml", text), ("prefabs/p.toml", "")]).unwrap();
    let says = ["scenes/x.toml:4: a camera on an object", "scenes/x.toml:1: the component 'driver' does nothing yet"];
    assert_eq!(s.warnings.len(), 2, "{:?}", s.warnings);
    assert!(s.warnings.iter().zip(says).all(|(w, says)| w.starts_with(says)), "{:?}", s.warnings);
    let off = text.replace("= true", "= { active = false }");
    let s = load(&[("scenes/x.toml", &off)]).unwrap();
    assert_eq!(s.warnings, Vec::<String>::new());
    let inside = "[[object]]\nname = \"a\"\ndriver = true\n";
    let s = load(&[("scenes/x.toml", "preload = [\"p\"]\n"), ("prefabs/p.toml", inside)]).unwrap();
    assert!(s.warnings.len() == 1 && s.warnings[0].starts_with("prefabs/p.toml:1: "), "{:?}", s.warnings);
}

#[test]
fn five_thousand_objects() {
    let mut text = String::new();
    for i in 0..1000 {
        let (x, z) = (i % 40, i / 40);
        text +=
            &format!("[[object]]\nname = \"house{i}\"\nmodel = \"house\"\npos = [{x}, 0, {z}]\nrot = [{i}, 0, 0]\n");
        for k in 0..4 {
            text += &format!("[[object]]\nname = \"house{i}/lamp{k}\"\npos = [{k}, 2, 0]\nlight = {{ power = {k} }}\n");
        }
    }
    let a = folder(vec![("scenes/x.toml".into(), text)]);
    let start = Instant::now();
    let s = SceneDesc::load(&a, "x").unwrap();
    let time = start.elapsed().as_secs_f32() * 1000.0;
    writeln!(std::io::stderr(), "5000 objects were read in {time:.0} ms").unwrap();
    assert_eq!(s.entity.len(), 5000);
    assert!(time < 5000.0, "reading took {time} ms");
}
