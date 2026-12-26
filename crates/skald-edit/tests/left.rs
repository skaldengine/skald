mod support;

use skald_edit::Project;
use support::Place;

const GAME: &str = "title = \"t\"\nstart = \"inn\"\n\n[build]\nleave_out = [\"mill\", \"trial\"]   # not yet\n";

#[test]
fn a_scene_the_build_leaves_out_stays_on_the_list_and_goes_from_it() {
    let scene = "[camera]\npos = [0, 1, 2]\n";
    let all =
        [("game.toml", GAME), ("scenes/inn.toml", scene), ("scenes/mill.toml", scene), ("scenes/trial.toml", scene)];
    let g = Place::new("left_out", &all);
    let mut p = Project::new(g.game());
    let plan = p.plan_move(&[("scenes/mill.toml".into(), "scenes/barn.toml".into())]);
    p.carry_out(&plan).unwrap();
    assert_eq!(g.read("game.toml"), GAME.replace("mill", "barn"));
    let plan = p.plan_delete(&["scenes/barn.toml".into()], None);
    assert!(plan.places.is_empty() && plan.notes[0].contains("no longer lists barn"), "{:?}", plan.notes);
    p.carry_out(&plan).unwrap();
    assert_eq!(p.left_out(), ["trial"]);
    assert!(!g.read("game.toml").contains("barn"));
    let plan = p.plan_delete(&["scenes/trial.toml".into()], Some("inn"));
    assert!(plan.places.is_empty(), "{:?}", plan.places);
    p.carry_out(&plan).unwrap();
    assert!(p.left_out().is_empty());
    (0..3).for_each(|_| drop(p.undo().unwrap()));
    assert_eq!(g.read("game.toml"), GAME);
}
