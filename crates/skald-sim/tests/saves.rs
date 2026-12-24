//! Spielstände leben länger als die Fassung, die sie schrieb: Was es noch gibt, bleibt, und was fehlt, wird genannt.
use glam::Vec2;
use skald_sim::{Deed, Done, Flat, Sim, SimDesc, rule::CELLS, share::Wish, town::col::*};

/// Die kleine Stadt, vorher geändert. Was am Anfang steht, zählt für einen Spielstand nicht
fn hamlet(change: impl FnOnce(&mut toml::Table)) -> SimDesc {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/hamlet.toml")).unwrap();
    let mut t: toml::Table = text.parse().unwrap();
    change(&mut t);
    SimDesc::read(&[("hamlet.toml".into(), toml::to_string(&t).unwrap())], &[]).unwrap()
}
fn take(t: &mut toml::Table, table: &str, name: &str) -> toml::Value {
    t[table].as_table_mut().unwrap().remove(name).unwrap()
}
fn days(s: &mut Sim, n: f32) {
    (0..(n * s.clock.per_day() as f32) as u32).for_each(|_| s.step());
}
/// Irgendwo, wo es passt
fn build(s: &mut Sim, kind: &str) -> usize {
    for k in 0..4000 {
        let at = [(k % 80) as f32 * 7.0 - 280.0, (k / 80) as f32 * 11.0 - 275.0];
        if let Ok(Done::New(t, id)) = s.grant(&Wish::Build { kind: kind.into(), at, yaw: 0.0 }) {
            return s.stage.tables[t].at(id).unwrap();
        }
    }
    panic!("no place for a {kind}");
}
fn count(s: &Sim, kind: &str) -> usize {
    let t = s.town.as_ref().unwrap();
    s.stage.tables[HOUSES].each().filter(|r| t.works(&s.stage, *r).name == kind).count()
}
fn town() -> Sim {
    let mut s = Sim::new(hamlet(|_| ()), &Flat, 5).unwrap();
    days(&mut s, 0.4);
    s
}
#[test]
fn building_steps_survive() {
    let mut a = town();
    build(&mut a, "market");
    let area = vec![[-100.0, -100.0], [-40.0, -100.0], [-40.0, -40.0], [-100.0, -40.0]];
    a.grant(&Wish::Zone { kind: Some("work".into()), area }).unwrap();
    build(&mut a, "tavern");
    a.grant(&Wish::Undo).unwrap();
    let mut b = Sim::load(a.desc.clone(), &Flat, &a.save().unwrap()).unwrap();
    assert!(b.lost.is_empty(), "{:?}", b.lost);
    assert_eq!(a.town.as_ref().unwrap().undo.len(), (2, 1));
    for w in [Wish::Redo, Wish::Undo, Wish::Undo, Wish::Undo] {
        a.grant(&w).unwrap();
        b.grant(&w).unwrap();
        assert_eq!(a.checksum(), b.checksum(), "{w:?}");
        assert_eq!(a.town.as_ref().unwrap().zones, b.town.as_ref().unwrap().zones);
    }
    assert!(b.grant(&Wish::Undo).is_err());
}
#[test]
fn what_a_newer_game_no_longer_has_is_named() {
    let mut a = town();
    build(&mut a, "brewery");
    let bytes = a.save().unwrap();
    let newer = hamlet(|t| {
        t.remove("start");
        take(t, "building", "brewery");
        take(t, "goods", "beer");
        take(t, "recipe", "beer");
        take(t, "trade", "buys");
        let homes = take(t, "zone", "homes");
        t["zone"].as_table_mut().unwrap().insert("flats".into(), homes);
        t["zone"]["work"]["build"].as_array_mut().unwrap().retain(|b| b.as_str() != Some("brewery"));
        // Neues dazwischen: Alle Nummern verschieben sich
        let hut = t["building"]["house"].clone();
        t["building"].as_table_mut().unwrap().insert("annex".into(), hut);
    });
    let mut b = Sim::load(newer, &Flat, &bytes).unwrap();
    println!("{:#?}", b.lost);
    let lost = b.lost.join("\n");
    assert!(["[building.brewery]", "[goods.beer]", "[zone.homes]"].iter().all(|w| lost.contains(w)), "{lost}");
    assert!(!lost.contains("bakery") && !lost.contains("bread"), "{lost}");
    for k in ["house", "bakery", "farm", "market"] {
        assert_eq!(count(&a, k), count(&b, k), "{k}");
    }
    assert_eq!(count(&b, "annex"), 0);
    // Darunter war die Brauerei
    assert!(b.town.as_ref().unwrap().undo.is_empty());
    days(&mut b, 1.0);
    assert!(b.stage.tables[PEOPLE].count() > 100);
}
#[test]
fn another_ground_keeps_what_lay_there() {
    let mut a = town();
    let smoke = a.stage.tables[CELLS].col("smoke").unwrap();
    let at = [62.0f32.to_bits(), 61.0f32.to_bits()];
    a.obey(Deed::Paint { col: smoke as u32, at, r: 30.0f32.to_bits(), v: 5.0f32.to_bits() }).unwrap();
    let newer = hamlet(|t| {
        let g = t["ground"].as_table_mut().unwrap();
        g.insert("area".into(), vec![-200_i64, -310, 340, 300].into());
        g.insert("cell".into(), 5_i64.into());
    });
    let mut b = Sim::load(newer, &Flat, &a.save().unwrap()).unwrap();
    assert!(b.lost.len() == 1 && b.lost[0].contains("[ground]"), "{:?}", b.lost);
    let here = |s: &Sim, p: Vec2| {
        let c = s.stage.ground.at(p.x, p.y);
        (s.stage.tables[CELLS].f(smoke)[c], s.town.as_ref().unwrap().zones[c])
    };
    assert_eq!(here(&b, Vec2::new(62.0, 61.0)), here(&a, Vec2::new(62.0, 61.0)));
    assert_eq!(here(&b, Vec2::new(62.0, 61.0)).0, 5.0);
    // Hier war früher nichts
    assert_eq!(here(&b, Vec2::new(330.0, 0.0)).1, 0);
    days(&mut b, 0.5);
}
#[test]
fn a_town_without_streets_goes_on() {
    let a = town();
    let newer = hamlet(|t| {
        t.remove("start");
        t.remove("road");
    });
    let mut b = Sim::load(newer, &Flat, &a.save().unwrap()).unwrap();
    assert!(b.lost.iter().any(|w| w.contains("[road")), "{:?}", b.lost);
    assert_eq!(a.stage.tables[HOUSES].count(), b.stage.tables[HOUSES].count());
    days(&mut b, 1.0);
    assert!(b.town.as_ref().unwrap().roads.live().count() == 0 && b.stage.tables[PEOPLE].count() > 0);
}
