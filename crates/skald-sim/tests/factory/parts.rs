//! Jede Art von Teil für sich: Greifer, Weiche, Tunnel, Rohr, Wagen.
use crate::help::*;
use skald_sim::{factory::col::*, share::Wish};

#[test]
fn arms_take_from_stores_and_boxes_fill_up() {
    // Greifer schauen dorthin, wo sie ablegen: yaw 270 = nach +x
    let row = r#"
[[start.part]]
kind = "maker"
pos = [-5.5, 0.5]
recipe = "a"
[[start.part]]
kind = "arm"
pos = [-4.5, 0.5]
yaw = 270
[[start.part]]
kind = "box"
pos = [-3.5, 0.5]
"#;
    let mut s = sim(&line(row));
    seconds(&mut s, 60.0);
    books(&s);
    let text = explain(&s, ARMS).join("\n");
    assert!(text.contains("from maker to box") && text.contains("waits: box is full"), "{text}");
    assert!(explain(&s, MACHINES)[0].contains("is full of a, nobody takes it"), "{}", explain(&s, MACHINES)[0]);
    // Ein zweiter Greifer räumt die Kiste
    let more = [("arm", -2.5, 270.0), ("shop", -1.5, 0.0)];
    for (kind, x, yaw) in more {
        wish(&mut s, Wish::Build { kind: kind.into(), at: [x, 0.5], yaw }).unwrap();
    }
    seconds(&mut s, 60.0);
    books(&s);
    assert!((50..=75).contains(&sold(&s, "a")), "{}", sold(&s, "a"));
}
#[test]
fn a_splitter_sorts_and_a_tunnel_goes_under() {
    let row = r#"
[part.splitter]
is = "splitter"
speed = 2
[part.tunnel]
is = "tunnel"
speed = 2
[part.only_a]
is = "store"
sells = { a = 1 }
open = true
[part.only_b]
is = "store"
sells = { b = 1 }
open = true
[[start.part]]
kind = "maker"
pos = [-9.5, 0.5]
recipe = "a"
[[start.part]]
kind = "maker"
pos = [-8.5, 2.5]
recipe = "b"
[[start.part]]
kind = "belt"
pos = [-8.5, 1.5]
[[start.run]]
kind = "belt"
points = [[-8.5, 0.5], [-4.5, 0.5]]
[[start.part]]
kind = "splitter"
pos = [-3.5, 0.5]
yaw = 270
only = "a"
[[start.run]]
kind = "belt"
points = [[-3.5, -0.5], [-3.5, -3.5]]
[[start.part]]
kind = "only_b"
pos = [-3.5, -4.5]
[[start.part]]
kind = "tunnel"
pos = [-2.5, 0.5]
yaw = 270
[[start.run]]
kind = "belt"
points = [[-0.5, -5.5], [-0.5, 5.5]]
[[start.part]]
kind = "tunnel"
pos = [1.5, 0.5]
yaw = 270
[[start.part]]
kind = "only_a"
pos = [2.5, 0.5]
"#;
    let mut s = sim(&line(row));
    seconds(&mut s, 60.0);
    books(&s);
    let text = [explain(&s, MACHINES), explain(&s, BELTS)].concat().join("\n");
    // „b“ geht zur Seite, „a“ geradeaus und unter dem Band hindurch
    assert!(sold(&s, "b") > 20 && sold(&s, "a") > 20, "{} {}\n{text}", sold(&s, "a"), sold(&s, "b"));
    assert!(text.contains("a goes straight on, everything else to the sides"), "{text}");
}
pub fn water() -> String {
    line(
        r#"
[goods.water]
flows = true
[recipe.water]
makes = { water = 10 }
seconds = 1
[recipe.wash]
from = { water = 20 }
makes = { b = 1 }
seconds = 1
[part.well]
recipes = ["water"]
[part.washer]
recipes = ["wash"]
open = true
[part.pipe]
is = "pipe"
holds = 50
[[start.part]]
kind = "well"
pos = [-5.5, 0.5]
[[start.run]]
kind = "pipe"
points = [[-4.5, 0.5], [0.5, 0.5], [0.5, 4.5]]
[[start.part]]
kind = "washer"
pos = [0.5, 5.5]
[[start.part]]
kind = "belt"
pos = [1.5, 5.5]
yaw = 270
[[start.part]]
kind = "shop"
pos = [2.5, 5.5]
"#,
    )
}
#[test]
fn pipes_carry_what_flows() {
    let mut s = sim(&water());
    seconds(&mut s, 120.0);
    books(&s);
    let all = [explain(&s, MACHINES), explain(&s, LINKS)].concat().join("\n");
    assert!((50..=60).contains(&sold(&s, "b")), "{}\n{all}", sold(&s, "b"));
}
pub fn wagons() -> String {
    line(
        r#"
[part.rail]
is = "rail"
[part.wagon]
is = "wagon"
speed = 4
holds = 20
[part.load]
is = "load"
open = true
holds = 60
[part.unload]
is = "unload"
open = true
holds = 60
[[start.run]]
kind = "rail"
points = [[-8.5, 0.5], [8.5, 0.5], [8.5, 6.5], [-8.5, 6.5], [-8.5, 0.5]]
[[start.part]]
kind = "wagon"
pos = [0.5, 0.5]
[[start.part]]
kind = "load"
pos = [-4.5, -0.5]
yaw = 180
[[start.part]]
kind = "maker"
pos = [-4.5, -3.5]
recipe = "a"
[[start.run]]
kind = "belt"
points = [[-4.5, -2.5], [-4.5, -1.5]]
[[start.part]]
kind = "unload"
pos = [4.5, 7.5]
[[start.run]]
kind = "belt"
points = [[4.5, 8.5], [4.5, 9.5]]
[[start.part]]
kind = "shop"
pos = [4.5, 10.5]
"#,
    )
}
#[test]
fn wagons_bring_goods_from_stop_to_stop() {
    let mut s = sim(&wagons());
    seconds(&mut s, 240.0);
    books(&s);
    let all = [explain(&s, WAGONS), explain(&s, MACHINES), explain(&s, LINKS)].concat().join("\n");
    assert!(sold(&s, "a") > 100, "{}\n{all}", sold(&s, "a"));
}
