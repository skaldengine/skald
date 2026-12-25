use crate::{act, fails, game, street, support::Place, trip, value};
use serde_json::{Value, json};
use skald_edit::Project;

const ROW: &str = r#"[[object]]
name = "a"
model = "crate"

[[object]]
name = "b"
model = "slab"
pos = [10, 1, 0]
rot = [90, 0, 0]

[[object]]
name = "c"
pos = [4, 0, 3]

[[object]]
name = "c/top"
model = "crate"
pos = [1, 0, 0]

[[object]]
name = "cart"
pos = [0, 0, 10]
rot = [90, 0, 0]
scale = 2

[[object]]
name = "cart/d"
model = "crate"
pos = [3, 0, 0]

[[object]]
name = "tree"
model = "crate"
pos = [7, 0, 0]
ground = true
"#;

fn row(name: &str) -> (Place, Project) {
    let (place, mut p) = game(name, &[("scenes/s.toml", ROW)]);
    p.sizes = [("crate", [[-0.5, 0.0, -0.5], [0.5, 1.0, 0.5]]), ("slab", [[-2.0, 0.0, -1.0], [2.0, 0.5, 1.0]])]
        .map(|(name, ends)| (name.to_string(), ends))
        .into();
    p.open_scene("s").unwrap();
    (place, p)
}
fn after(name: &str, args: Value, what: &str) -> Value {
    let (place, mut p) = row(&name.replace('.', "_"));
    let answer = trip(&place, &mut p, name, args);
    assert!(answer.warnings.is_empty(), "{:?}", answer.warnings);
    value(&mut p, what, "pos")
}

#[test]
fn objects_line_up_by_their_real_sides_and_the_first_one_stays() {
    let low = || json!({"what": ["a", "b", "c"], "axis": "x", "to": "low"});
    assert_eq!(after("object.align", low(), "a"), json!([0, 0, 0]));
    assert_eq!(after("object.align", low(), "b"), json!([0.5, 1, 0]));
    assert_eq!(after("object.align", low(), "c"), json!([-1, 0, 3]));
    let middle = json!({"what": ["a", "b"], "axis": "x"});
    assert_eq!(after("object.align", middle, "b"), json!([0, 1, 0]));
    let turned = json!({"what": ["a", "cart/d"], "axis": "x", "to": "low"});
    assert_eq!(after("object.align", turned, "cart/d"), json!([3, 0, 0.25]));
}

#[test]
fn gaps_are_equal_or_as_wide_as_asked() {
    let even = json!({"what": ["b", "a", "c"], "axis": "x"});
    assert_eq!(after("object.spread", even, "c"), json!([3.75, 0, 3]));
    let stack = json!({"what": ["a", "b", "c"], "axis": "y", "gap": 0});
    assert_eq!(after("object.spread", stack, "c"), json!([4, 1.5, 3]));
    let apart = json!({"what": ["a", "tree"], "axis": "x", "gap": 2});
    assert_eq!(after("object.spread", apart, "tree"), json!([3, 0, 0]));
}

#[test]
fn what_cannot_be_measured_is_said() {
    let (_place, mut p) = row("arrange_no");
    let what = json!({"what": ["a", "b", "c"], "axis": "x"});
    assert_eq!(p.models_to_measure("object.align", &what.clone().into()).unwrap(), ["crate", "slab"]);
    assert!(p.models_to_measure("object.set", &what.clone().into()).unwrap().is_empty());
    let mut no = |name: &str, args: Value| fails(&mut p, name, args);
    assert!(no("object.align", json!({"what": "a", "axis": "x"})).contains("at least two"));
    assert!(no("object.align", json!({"what": ["a", "tree"], "axis": "y"})).contains("stands on the terrain"));
    assert!(no("object.align", json!({"what": ["a", "b"], "axis": "w"})).contains("has to be one of x, y, z"));
    p.sizes.remove("slab");
    let answer = act(&mut p, "object.align", what);
    assert_eq!(answer.warnings, ["the size of the model slab is not known, so its origin was taken"]);
}

#[test]
fn objects_go_down_as_far_as_measured_whatever_their_parent_looks_like() {
    assert_eq!(after("object.ground", json!({"what": "b", "with": {"b": 1}}), "b"), json!([10, 0, 0]));
    assert_eq!(after("object.ground", json!({"what": "cart/d", "with": {"cart/d": 1}}), "cart/d"), json!([3, -0.5, 0]));
    let (_place, mut p) = row("ground_some");
    let what = json!({"what": ["a", "c", "c/top", "tree"], "with": {"a": 0.001, "c": null, "tree": 3}});
    let answer = act(&mut p, "object.ground", what);
    assert!(answer.changed.is_empty(), "{:?}", answer.changed);
    assert!(answer.warnings[0].contains("nothing below 'c'"), "{:?}", answer.warnings);
    assert!(answer.warnings[1].contains("'tree' has ground = true"), "{:?}", answer.warnings);
    let mut no = |with: Value| fails(&mut p, "object.ground", json!({"what": ["a", "b"], "with": with}));
    assert!(no(json!({"a": 1, "x": 1})).contains("'x' is none of the objects to set down, these are: a, b"));
    assert!(no(json!({"a": 1})).contains("add b=0.5"));
    assert!(no(json!({"a": 1, "b": "much"})).contains("b needs a number"));
    assert!(no(json!({})).contains("say how many metres"));
}

#[test]
fn what_has_to_be_measured_says_where_it_stands_in_the_files() {
    let (_place, mut p) = street("ground");
    let what = json!({"what": ["taxi", "taxi/lamp_l", "patrol/lamp_l", "crate#2"], "scene": "street"});
    let (scene, all) = p.objects_to_ground("object.ground", &what.into()).unwrap().unwrap();
    let places: Vec<_> = all.iter().map(|s| (s.path.as_str(), s.hangs, s.stated.clone().unwrap())).collect();
    let line = |n: u32| ("scenes/street.toml".to_string(), n);
    assert_eq!(scene, "street");
    assert_eq!(places, [("taxi", false, line(6)), ("patrol/lamp_l", true, line(12)), ("crate#2", false, line(22))]);
    assert_eq!(all[1].made, Some(("prefabs/car.toml".to_string(), 34)));
    let given = json!({"what": "taxi", "scene": "street", "with": {"taxi": 1}});
    assert_eq!(p.objects_to_ground("object.ground", &given.into()).unwrap(), None);
    let inside = json!({"what": "lamp_l", "scene": "prefabs/car"});
    let error = p.objects_to_ground("object.ground", &inside.into()).unwrap_err().to_string();
    assert!(error.contains("the prefab 'car' stands nowhere"), "{error}");
}
