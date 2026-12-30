mod support;

use skald_core::assets::Assets;
use skald_edit::{Project, actions::Args, json};
use support::Place;

const LAND: &str = "size = 256\nbase = 5\n\n[[ground]]\nname = \"soil\"\nmaterial = { set = \"clay\" }\n";

fn set(a: &Assets) -> String {
    let all = a.materials().unwrap();
    all.into_iter().find(|m| m.0 == "land_l_soil").unwrap().1.a.set
}
fn act(p: &mut Project, a: &Assets, name: &str, args: skald_edit::Value) {
    p.act(name, &Args::from(args)).map_err(|e| format!("{e:#}")).unwrap();
    p.publish(a);
}

#[test]
fn a_land_follows_the_editor_its_commands_and_their_undo() {
    let g =
        Place::new("land_told", &[("materials.toml", ""), ("lands/l.toml", LAND), ("scenes/s.toml", "land = \"l\"\n")]);
    let (a, mut p) = (g.assets(), Project::new(g.game()));
    assert_eq!(set(&a), "clay");
    let to = |v: &str| json!({"file": "lands/l.toml", "key": "ground.soil.material.set", "value": v});

    act(&mut p, &a, "data.set", to("sand"));
    assert_eq!((set(&a), g.read("lands/l.toml")), ("sand".into(), LAND.into()), "changed, not saved");
    p.undo().unwrap();
    p.publish(&a);
    assert_eq!(set(&a), "clay", "taken back");
    p.redo().unwrap();
    p.publish(&a);
    assert_eq!(set(&a), "sand", "done again");
    p.save().unwrap();
    p.publish(&a);
    assert!(a.unsaved.all().is_empty());
    assert_eq!(set(&a), "sand", "saved");
    p.undo().unwrap();
    p.publish(&a);
    assert_eq!(set(&a), "clay", "taken back after saving");
    p.save().unwrap();
    p.publish(&a);
    assert_eq!((set(&a), g.read("lands/l.toml")), ("clay".into(), LAND.into()));

    let before = a.land("l").unwrap();
    let hill = json!({"kind": "plateau", "points": ["0,0"], "with": {"height": 9}, "land": "l"});
    act(&mut p, &a, "land.add", hill);
    let after = a.land("l").unwrap();
    assert!(after.at([0.0; 2].into()) > before.at([0.0; 2].into()) + 1.0, "a new hill");
    p.undo().unwrap();
    p.publish(&a);
    assert_eq!(a.land("l").unwrap().at([0.0; 2].into()), before.at([0.0; 2].into()), "the hill is gone");
}
