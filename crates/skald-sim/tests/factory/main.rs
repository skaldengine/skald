//! Eine Fabrik: Bänder, Greifer, Weichen, Tunnel, Rohre, Schienen, Strom, Bauen und Speichern.
mod help;
mod parts;
mod spare;

use help::*;
use skald_sim::{Done, Flat, Sim, SimDesc, factory::col::*, share::Wish, trial::stuck};

const WORKS: &str = include_str!("../works.toml");
/// Das Beispiel aus der Dokumentation muss laufen, wie es dort steht
const PAGE: &str = include_str!("../../../../docs/en/factories.md");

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
fn what_is_missing_is_named() {
    let works = WORKS.replace("\r\n", "\n");
    // Ohne Windrad fängt nichts an: Der Bohrer für die Kohle braucht selbst Strom
    let dark = works.replace("kind = \"windmill\"\npos = [-9.5, 0.5]", "kind = \"pole\"\npos = [-9.5, 0.5]");
    let mut s = sim(&dark);
    seconds(&mut s, 60.0);
    let why = stuck(&s).unwrap();
    assert!(why.contains("without power") && why.contains("nothing makes power"), "{why}");
    // Ein einziger Bohrer ist zu wenig für den Ofen
    let mut s = sim(&works.replace(
        "[recipe.ore]                    # one run: whole numbers, and how long it takes\n\
         makes = { ore = 1 }\nseconds = 1",
        "[recipe.ore]\nmakes = { ore = 1 }\nseconds = 3",
    ));
    seconds(&mut s, 120.0);
    let why = stuck(&s).unwrap();
    assert!(why.contains("ore") && why.contains("drill"), "{why}");
    let e = SimDesc::read(&[("w.toml".into(), works.replace("speed = 2 ", "speed = 9 "))], &[]).unwrap_err();
    assert!(format!("{e:#}").contains("needs [time] tick"), "{e:#}");
}
#[test]
fn the_example_of_the_docs_works() {
    let page = PAGE.replace("\r\n", "\n");
    let text = page.split("```toml\n").nth(1).unwrap().split("```").next().unwrap();
    let mut s = sim(text);
    seconds(&mut s, 120.0);
    books(&s);
    assert!(sold(&s, "gear") > 5, "{:?}", stuck(&s));
}
