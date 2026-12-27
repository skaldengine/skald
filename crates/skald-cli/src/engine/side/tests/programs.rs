use super::*;
use skald_core::scene::SceneDesc;

const MATERIALS: &str = r#"
[pane]
a = { set = "" }
glass = {}
[stain]
a = { set = "" }
decal = {}
[wall]
a = { set = "", depth = 0.03 }
"#;
const RING: &str = r#"
land = "hill"
[camera]
pos = [0, 9, 9]
target = [0, 2, 0]
[env.contact]
[[decal]]
material = "stain"
pos = [0, 2, 0]
"#;

fn race(name: &str, more: &str) -> Place {
    let p = Place::new(name);
    std::fs::write(p.0.join("games/t/materials.toml"), MATERIALS).unwrap();
    std::fs::write(p.0.join("games/t/scenes/ring.toml"), format!("{RING}{more}")).unwrap();
    p
}

#[test]
fn a_race_behind_a_flat_menu_asks_for_no_more_programs() {
    let p = race("race", "");
    let mut e = p.begun(None, Some(Assets::open(&p.root(), "t").unwrap()));
    frame(&mut e);
    leave(&mut e, "ring");
    (0..4).for_each(|_| frame(&mut e));
    let late: Vec<_> = e.r.pipelines.late().collect();
    assert!(late.is_empty(), "{late:?} should have been prepared behind the page");

    let mut e = p.begun(None, None);
    frame(&mut e);
    leave(&mut e, "ring");
    frame(&mut e);
    assert!(e.r.pipelines.late().any(|n| n == "resolve_marked"), "a film only takes what it meets");
}
#[test]
fn a_scene_that_cannot_be_read_still_names_its_shaders() {
    let p = race("broken", "[[entity]]\nmodle = \"box\"\n");
    let a = Assets::open(&p.root(), "t").unwrap();
    assert!(SceneDesc::load(&a, "ring").is_err());
    let r = wanted(&a, "menu", true).unwrap().rare;
    assert!(r.contact && r.far && r.decals && !r.hair, "{r:?}");
}
