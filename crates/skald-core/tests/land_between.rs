#[allow(dead_code)]
mod support;

use skald_core::{land::Country, scene::SceneDesc, world::World};
use std::sync::Arc;
use support::{game, place};

const LAND: &str = "size = 512\ngrid = 4\nbase = 20\nhorizon = 0\n[[layer]]\nkind = \"hills\"\nheight = 24\nsize = 180\n\
                    [[spline]]\nname = \"lane\"\nkind = \"road\"\nwidth = 8\nsurface = \"asphalt\"\n\
                    rows = \"\"\"\n-120 -60\n0 -80\n90 40\n\"\"\"\n";

fn roads(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut all: Vec<String> = all.filter(|m| m.starts_with("land_l_lane")).collect();
    all.sort();
    all
}
fn told(s: &SceneDesc) -> Vec<String> {
    roads(s.entity.iter().map(|e| e.model.clone()))
}
fn standing(w: &World) -> Vec<String> {
    roads(w.entities.iter().map(|e| e.model.clone()))
}
fn country(w: &World) -> Arc<Country> {
    w.scape.as_ref().expect("the scene has no land").country.clone()
}

#[test]
fn a_land_saved_during_a_start_does_not_mix_with_the_old_one() {
    let a = game("land_between", &[("scenes/s.toml", "land = \"l\"\n"), ("lands/l.toml", LAND)]);
    let before = a.scene("s").unwrap();
    let old = told(&before);
    assert!(!old.is_empty());
    std::fs::write(place("land_between").join("games/t/lands/l.toml"), LAND.replace("0 -80", "0 -20")).unwrap();

    let w = World::new(&a, "s", before, 7).unwrap();
    assert_eq!(standing(&w), old);
    assert_eq!(roads(country(&w).parts.iter().map(|p| p.model.clone())), old, "ground and roads are of one state");
    let needs = w.zone_needs().0.models;
    assert!(old.iter().all(|m| needs.contains(m)), "the card gets the roads that stand there");
    assert!(w.scene.under.0.is_none(), "the scene lets go of the land");

    let gone = Arc::downgrade(&country(&w));
    let after = a.scene("s").unwrap();
    let new = told(&after);
    assert!(!new.is_empty() && new.iter().any(|m| !old.contains(m)));
    let next = World::new(&a, "s", after, 7).unwrap();
    assert_eq!(standing(&next), new);
    assert!(gone.upgrade().is_some());
    drop(w);
    assert!(gone.upgrade().is_none(), "nothing keeps the old land");
}
