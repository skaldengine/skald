use crate::{act, fails, game, support::Place, trip, value};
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
