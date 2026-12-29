mod made;

use made::{Shelf, ground, lines, make, moved, text};
use skald_land::Land;

fn same(a: &Land, b: &Land, what: &str) {
    assert!(a.field.v == b.field.v, "{what}: the field");
    assert!(lines(a) == lines(b), "{what}: the lines");
    assert!(ground(a, 60) == ground(b, 60), "{what}: the ground");
}
#[test]
fn a_land_from_the_shelf_is_the_fresh_one() {
    let (shelf, text) = (Shelf::default(), text(1024.0, 40, 300.0));
    let (fresh, stored) = (make(&text, Some(&shelf), None), make(&text, Some(&shelf), None));
    same(&fresh, &stored, "stored");
    same(&fresh, &make(&text, None, None), "without a shelf");
}
#[test]
fn after_a_change_it_is_the_land_from_scratch() {
    let first = text(1024.0, 60, 300.0);
    let old = make(&first, None, None);
    same(&old, &make(&first, None, Some(&old)), "nothing changed");
    let gone = first.replacen("name = \"way7\"\n", "name = \"way7\"\noff = true\n", 1);
    let wide = first.replacen("name = \"way17\"\n", "name = \"way17\"\nblend = 40\n", 1);
    let soil = first.replacen("away = { road = 14 }", "away = { road = 20 }", 1);
    let hills = first.replacen("height = 120", "height = 110", 1);
    let all = [("moved", moved(&first, "way2")), ("last", moved(&first, "way59")), ("off", gone), ("wide", wide)];
    for (what, text) in all.into_iter().chain([("soil", soil), ("hills", hills)]) {
        same(&make(&text, None, Some(&old)), &make(&text, None, None), what);
    }
}
#[test]
fn what_a_change_does_not_touch_stays() {
    let mut first = text(1024.0, 60, 300.0).replace("away = { road = 14 }", "away = { river = 14 }");
    let far = "[[spline]]\nname = \"far\"\nkind = \"road\"\nrows = \"\"\"\n-500 -500\n-480 -505\n\"\"\"\n";
    first.push_str(far);
    let old = make(&first, None, None);
    let new = make(&moved(&first, "far"), None, Some(&old));
    let print = |l: &Land| lines(l).len();
    assert!(print(&old) > 0 && new.again == old.lines.len() - 3, "{} of {}", new.again, old.lines.len());
}
