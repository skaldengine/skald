//! Eine Fabrik: Bänder, Greifer, Weichen, Tunnel, Rohre, Schienen, Strom, Bauen und Speichern.
use skald_sim::{Deed, Done, Flat, Sim, SimDesc, factory::col::*, share::Wish, trial::stuck};

const WORKS: &str = include_str!("works.toml");

fn sim(text: &str) -> Sim {
    Sim::new(SimDesc::read(&[("works.toml".into(), text.into())], &[]).unwrap(), &Flat, 1).unwrap()
}
fn seconds(s: &mut Sim, n: f32) {
    (0..(n / s.stage.tick) as u32).for_each(|_| s.step());
}
/// Nichts geht verloren und nichts entsteht aus dem Nichts
fn books(s: &Sim) {
    for (good, have, should) in s.factory.as_ref().unwrap().balance(&s.stage) {
        assert_eq!(have, should, "{good}");
    }
}
/// Verkaufte Stücke dieser Ware
fn sold(s: &Sim, good: &str) -> u64 {
    let f = s.factory.as_ref().unwrap();
    f.books.sold[f.list.good(good).unwrap()]
}
fn explain(s: &Sim, table: usize) -> Vec<String> {
    let f = s.factory.as_ref().unwrap();
    s.stage.tables[table].each().map(|r| f.explain(&s.stage, table, r)).collect()
}
fn wish(s: &mut Sim, w: Wish) -> Result<Done, String> {
    s.obey(Deed::Wish(w)).map_err(|e| format!("{e:#}"))
}
/// Quelle, etwas dazwischen, Laden. Alles auf einer Zeile, eine Ware „a“ und eine „b“
fn line(parts: &str) -> String {
    format!(
        r#"
[time]
tick = 0.125
[ground]
area = [-20, -20, 20, 20]
[goods.a]
[goods.b]
[recipe.a]
makes = {{ a = 1 }}
seconds = 1
[recipe.b]
makes = {{ b = 1 }}
seconds = 1
[part.belt]
is = "belt"
speed = 2
[part.arm]
is = "arm"
seconds = 0.5
[part.maker]
recipes = ["a", "b"]
open = true
[part.box]
is = "store"
holds = 10
[part.shop]
is = "store"
sells = {{ a = 1, b = 1 }}
open = true
{parts}"#
    )
}

#[test]
fn ore_becomes_gears_and_gears_become_money() {
    let mut s = sim(WORKS);
    seconds(&mut s, 60.0);
    let text = [explain(&s, MACHINES), explain(&s, BELTS)].concat().join("\n");
    assert!(sold(&s, "gear") > 0, "{text}\n{:?}", stuck(&s));
    seconds(&mut s, 240.0);
    books(&s);
    // Der Ofen schafft 30 Eisen in der Minute, die Presse braucht je zwei
    let f = s.factory.as_ref().unwrap();
    let gear = f.rate(&s.stage, f.list.good("gear").unwrap());
    assert!((gear.made - 15.0).abs() < 1.5 && gear.could == 15.0, "{gear:?}\n{text}");
    let money = f.books.money.unwrap();
    assert_eq!(money, 200.0 + 12.0 * sold(&s, "gear") as f64);
}
#[test]
fn the_same_again_and_from_a_save() {
    let (mut a, mut b) = (sim(WORKS), sim(WORKS));
    seconds(&mut a, 40.0);
    seconds(&mut b, 40.0);
    assert!(a.save().unwrap() == b.save().unwrap());
    let bytes = a.save().unwrap();
    let mut c = Sim::load(a.desc.clone(), &Flat, &bytes).unwrap();
    seconds(&mut a, 40.0);
    seconds(&mut c, 40.0);
    assert!(a.save().unwrap() == c.save().unwrap());
    // Und als Textdatei: dieselben Teile
    let f = a.factory.as_ref().unwrap();
    let plan = f.plan(&a.stage);
    let bare = WORKS.split("[[start.part]]").next().unwrap();
    let d = sim(&format!("{bare}{plan}"));
    assert_eq!(f.kinds(&a.stage), d.factory.as_ref().unwrap().kinds(&d.stage), "{plan}");
}
#[test]
fn building_costs_money_and_can_be_taken_back() {
    let mut s = sim(WORKS);
    let money = |s: &Sim| s.factory.as_ref().unwrap().books.money.unwrap();
    let build = |kind: &str, at| Wish::Build { kind: kind.into(), at, yaw: 0.0 };
    let no = wish(&mut s, build("furnace", [-7.0, -4.0])).unwrap_err();
    assert!(no.contains("in the way") || no.contains("already"), "{no}");
    let no = wish(&mut s, build("drill", [10.0, 10.0])).unwrap_err();
    assert!(no.contains("there is no coal or ore in the ground here"), "{no}");
    wish(&mut s, build("furnace", [-7.0, 12.0])).unwrap();
    assert_eq!(money(&s), 170.0);
    wish(&mut s, Wish::Undo).unwrap();
    assert_eq!(money(&s), 200.0);
    wish(&mut s, Wish::Redo).unwrap();
    assert_eq!(money(&s), 170.0);
    let run = Wish::Road { kind: "belt".into(), points: vec![[-5.5, 12.5], [4.5, 12.5], [4.5, 18.5]] };
    wish(&mut s, run).unwrap();
    assert_eq!(money(&s), 153.0);
    let area = vec![[-10.0, 10.0], [10.0, 10.0], [10.0, 19.9], [-10.0, 19.9]];
    let Ok(Done::Many(n)) = wish(&mut s, Wish::Zone { kind: None, area }) else { panic!() };
    assert_eq!((n, money(&s)), (18, 200.0));
    let no = wish(&mut s, build("press", [0.0, 15.0]))
        .and_then(|_| (0..9).try_for_each(|k| wish(&mut s, build("press", [k as f32 * 2.0 - 18.0, 11.0])).map(drop)));
    assert!(no.as_ref().unwrap_err().contains("costs 40, there is only 0"), "{no:?}");
}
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
#[test]
fn pipes_carry_what_flows() {
    let text = line(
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
    );
    let mut s = sim(&text);
    seconds(&mut s, 120.0);
    books(&s);
    let all = [explain(&s, MACHINES), explain(&s, LINKS)].concat().join("\n");
    assert!((50..=60).contains(&sold(&s, "b")), "{}\n{all}", sold(&s, "b"));
}
#[test]
fn wagons_bring_goods_from_stop_to_stop() {
    let text = line(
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
    );
    let mut s = sim(&text);
    seconds(&mut s, 240.0);
    books(&s);
    let all = [explain(&s, WAGONS), explain(&s, MACHINES), explain(&s, LINKS)].concat().join("\n");
    assert!(sold(&s, "a") > 100, "{}\n{all}", sold(&s, "a"));
}
#[test]
fn what_is_missing_is_named() {
    // Ohne Windrad fängt nichts an: Der Bohrer für die Kohle braucht selbst Strom
    let dark = WORKS.replace("kind = \"windmill\"\npos = [-9.5, 0.5]", "kind = \"pole\"\npos = [-9.5, 0.5]");
    let mut s = sim(&dark);
    seconds(&mut s, 60.0);
    let why = stuck(&s).unwrap();
    assert!(why.contains("without power") && why.contains("nothing makes power"), "{why}");
    // Ein einziger Bohrer ist zu wenig für den Ofen
    let mut s = sim(&WORKS.replace(
        "[recipe.ore]                    # one run: whole numbers, and how long it takes\n\
         makes = { ore = 1 }\nseconds = 1",
        "[recipe.ore]\nmakes = { ore = 1 }\nseconds = 3",
    ));
    seconds(&mut s, 120.0);
    let why = stuck(&s).unwrap();
    assert!(why.contains("ore") && why.contains("drill"), "{why}");
    let e = SimDesc::read(&[("w.toml".into(), WORKS.replace("speed = 2 ", "speed = 9 "))], &[]).unwrap_err();
    assert!(format!("{e:#}").contains("needs [time] tick"), "{e:#}");
}
