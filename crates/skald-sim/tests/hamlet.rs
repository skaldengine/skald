//! Eine Stadt: Leben, Bücher, Wiederholbarkeit, Bauen, Speichern.
use glam::Vec2;
use skald_sim::{
    Flat, Sim, SimDesc,
    table::{X, Z},
    town::col::*,
};

fn text() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/hamlet.toml")).unwrap()
}
fn hamlet(seed: u64, changes: &[(&str, &str)]) -> Sim {
    let c: Vec<_> = changes.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    Sim::new(SimDesc::read(&[("hamlet.toml".into(), text())], &c).unwrap(), &Flat, seed).unwrap()
}
fn days(s: &mut Sim, n: f32) {
    (0..(n * s.clock.per_day() as f32) as u32).for_each(|_| s.step());
}
fn books(s: &Sim) {
    for f in s.town.as_ref().unwrap().balance(&s.stage) {
        let off = (f.have - f.should).abs();
        assert!(off <= f.should.abs().max(100.0) * 2e-3, "{}: {} instead of {}", f.name, f.have, f.should);
    }
}
fn show(s: &Sim) {
    let last = |n: &str| s.series.last(n).unwrap_or(-1.0);
    let v =
        ["people", "buildings", "idle", "open", "beds", "mood", "money", "purse", "wage", "price.bread", "stock.bread"];
    let w = [
        "price.grain",
        "price.wood",
        "need.food",
        "need.warmth",
        "need.company",
        "starved",
        "died",
        "born",
        "left",
        "arrived",
    ];
    println!("day {:.0} {:?}", s.clock.day(), v.map(|n| (n, last(n))));
    println!("   {:?}", w.map(|n| (n, last(n))));
}
#[test]
fn it_lives_for_a_year() {
    let mut s = hamlet(1, &[]);
    show(&s);
    let n = s.stage.tables[PEOPLE].count();
    assert!((420..=520).contains(&n), "{n}");
    for _ in 0..12 {
        days(&mut s, 1.0);
        show(&s);
        books(&s);
    }
    let last = |n: &str| s.series.last(n).unwrap();
    assert!(last("people") > 350.0 && last("mood") > 0.4 && last("need.food") > 0.4);
    let t = s.town.as_ref().unwrap();
    println!("{}", t.explain(&s.stage, PEOPLE, 3));
    println!("{}", t.explain(&s.stage, HOUSES, 5));
    println!("{:?} walk {:?}", t.spent, s.spent);
}
#[test]
fn again_and_from_a_save() {
    let mut a = hamlet(7, &[]);
    let mut b = hamlet(7, &[]);
    days(&mut a, 1.3);
    days(&mut b, 1.3);
    assert_eq!(a.checksum(), b.checksum());
    let bytes = a.save().unwrap();
    println!("{} people: {} bytes", a.stage.tables[PEOPLE].count(), bytes.len());
    let mut c = Sim::load(a.desc.clone(), &Flat, &bytes).unwrap();
    assert_eq!(a.checksum(), c.checksum());
    days(&mut a, 1.0);
    days(&mut c, 1.0);
    assert_eq!(a.checksum(), c.checksum(), "it goes on as if nothing had happened");
    assert!(Sim::load(a.desc.clone(), &Flat, &bytes[..bytes.len() / 2]).is_err());
    // Ein neueres Spiel mit einer Hausart und einer Ware mehr, und ohne die Brauerei
    let t = text().replace("[building.brewery]", "[building.attic]").replace("\"brewery\", ", "")
        + "\n[goods.ale]\nprice = 2\n";
    let d = SimDesc::read(&[("hamlet.toml".into(), t)], &[]).unwrap();
    let mut n = Sim::load(d, &Flat, &bytes).unwrap();
    days(&mut n, 0.5);
    let name = |s: &Sim, r: usize| s.town.as_ref().unwrap().works(&s.stage, r).name.clone();
    let count = |s: &Sim, k: &str| s.stage.tables[HOUSES].each().filter(|r| name(s, *r) == k).count();
    assert!(count(&n, "bakery") > 0 && count(&n, "attic") == 0);
}
#[test]
fn building_and_taking_back() {
    let mut s = hamlet(3, &[]);
    days(&mut s, 0.3);
    let Sim { town, stage, .. } = &mut s;
    let t = town.as_mut().unwrap();
    let (money, houses, roads) = (t.books.money, stage.tables[HOUSES].count(), t.roads.live().count());
    let market = t.list.works.iter().position(|w| w.name == "market").unwrap();
    let f = t.fits(stage, market, Vec2::new(-290.0, -290.0), 0.0);
    assert!(f.why.contains("street"), "{}", f.why);
    // Wo gerade niemand wohnt: neben den Höfen
    let lane = |x: f32| [Vec2::new(x, 0.0), Vec2::new(x, -150.0), Vec2::new(x + 40.0, -200.0)];
    let x = (0..30).map(|k| -280.0 + k as f32 * 4.0).find(|x| t.road(stage, 0, &lane(*x)).is_ok()).expect("no lane");
    let near = (0..40).flat_map(|k| [-12.0, 12.0].map(|d| Vec2::new(x + d, -10.0 - k as f32 * 3.0)));
    let spot = near.into_iter().find(|p| t.fits(stage, market, *p, 0.0).why.is_empty()).expect("no free place");
    let id = t.build(stage, market, spot, 0.0).unwrap();
    assert!(money - t.books.money > 300.0 && stage.tables[HOUSES].count() == houses + 1);
    let again = t.build(stage, market, spot, 0.0).unwrap_err();
    assert!(again.to_string().contains("in the way"), "{again}");
    (0..2).for_each(|_| assert!(t.undo(stage).unwrap()));
    assert!((money - t.books.money).abs() < 0.01, "{money} {}", t.books.money);
    assert_eq!((stage.tables[HOUSES].count(), stage.tables[HOUSES].at(id)), (houses, None));
    (0..2).for_each(|_| assert!(t.redo(stage).unwrap()));
    assert_eq!(stage.tables[HOUSES].count(), houses + 1);
    // Abgerissen und zurückgenommen ist es dasselbe Haus: Auch der Schritt davor nimmt es noch zurück
    let at = t.fits(stage, market, spot, 0.0).at;
    let h = &stage.tables[HOUSES];
    let near = |r: &usize| Vec2::new(h.f(X)[*r], h.f(Z)[*r]).distance(at) < 1.0;
    let id = h.each().find(near).map(|r| h.id(r)).expect("the market is gone");
    t.demolish(stage, id).unwrap();
    // Auch mit leerer Kasse: Bezahlt war es ja schon
    let had = std::mem::take(&mut t.books.money);
    assert!(t.undo(stage).unwrap());
    t.books.money += had;
    assert!(t.undo(stage).unwrap());
    assert_eq!(stage.tables[HOUSES].count(), houses);
    assert!(t.redo(stage).unwrap() && stage.tables[HOUSES].count() == houses + 1);
    // Mitten durch die Stadt: Alle finden trotzdem weiter
    let seg = t.roads.nearest(Vec2::new(0.0, 50.0), 20.0).unwrap().spot.seg;
    t.demolish_road(stage, seg).unwrap();
    books(&s);
    days(&mut s, 0.7);
    books(&s);
    let Sim { town, stage, .. } = &mut s;
    let t = town.as_mut().unwrap();
    assert!(t.undo(stage).unwrap());
    let _ = roads;
    days(&mut s, 0.5);
    books(&s);
}
/// Was `fits` nennt, passt auch, wenn man genau dort noch einmal fragt: So bauen Skripte
#[test]
fn a_place_that_fits_stays() {
    let mut s = hamlet(3, &[]);
    let Sim { town, stage, .. } = &mut s;
    let t = town.as_mut().unwrap();
    t.fresh(stage);
    let mut n = 0;
    for kind in 0..t.list.works.len() {
        for p in (0..2500).map(|k| Vec2::new((k % 50) as f32 * 8.0 - 200.0, (k / 50) as f32 * 8.0 - 200.0)) {
            let f = t.fits(stage, kind, p, 0.0);
            if !f.ok() || f.spot.is_none() {
                continue;
            }
            let again = t.fits(stage, kind, f.at, f.yaw);
            assert!(again.ok() && again.at.distance(f.at) < 0.01, "{p} {} {} {}", f.at, again.at, again.why);
            n += 1;
        }
    }
    assert!(n > 100, "{n}");
}
/// Ein Speicher füllt sich, gibt ab, wenn niemand mehr etwas macht, und nichts verschwindet dabei
#[test]
fn a_granary_lasts_through_a_bad_week() {
    let barn = "\n[building.barn]\nsize = [9, 9]\nworkers = 2\npublic = true\nkeeps = [\"grain\"]\nstore = 300\n\
                carts = 2\n[[start.building]]\nkind = \"barn\"\npos = [-60, 20]\n";
    let d = SimDesc::read(&[("hamlet.toml".into(), text() + barn)], &[]).unwrap();
    let mut s = Sim::new(d, &Flat, 6).unwrap();
    let kind = |s: &Sim, r: usize| s.town.as_ref().unwrap().works(&s.stage, r).name.clone();
    let h = s.stage.tables[HOUSES].each().find(|h| kind(&s, *h) == "barn").unwrap();
    let grain = s.town.as_ref().unwrap().list.good("grain").unwrap();
    let col = s.town.as_ref().unwrap().list.stock(grain);
    let (mut most, mut gave) = (0.0f32, false);
    for _ in 0..40 {
        days(&mut s, 0.25);
        let now = s.stage.tables[HOUSES].f(col)[h];
        gave |= now < most - 5.0;
        most = most.max(now);
    }
    println!("{most} {}", s.town.as_ref().unwrap().explain(&s.stage, HOUSES, h));
    assert!(most > 15.0 && gave, "{most}");
    books(&s);
}
/// Was am Anfang dasteht, hat niemand bezahlt, auch nicht mit Waren und auf besonderem Boden
#[test]
fn the_first_houses_cost_nothing() {
    let hut = "\n[building.hut]\nsize = [6, 6]\non = \"smoke < 1\"\ncost = { money = 1e9, wood = 5 }\n\
               [[start.building]]\nkind = \"hut\"\npos = [-60, 20]\n";
    let d = SimDesc::read(&[("hamlet.toml".into(), text() + hut)], &[]).unwrap();
    let s = Sim::new(d, &Flat, 6).unwrap();
    let name = |h: usize| &s.town.as_ref().unwrap().works(&s.stage, h).name[..];
    assert_eq!(s.stage.tables[HOUSES].each().filter(|h| name(*h) == "hut").count(), 1);
}
/// Wen eine Regel fortnimmt, der fehlt danach auch zu Hause und bei der Arbeit, und das Geld stimmt noch
#[test]
fn what_a_rule_takes_is_gone_everywhere() {
    let rule = |what: &str| SimDesc::read(&[("hamlet.toml".into(), text() + what)], &[]).unwrap();
    let old = "\n[[rule]]\nfor = \"people\"\nwhen = \"age > 60\"\nremove = true\nevent = \"taken\"\n\
               [[rule]]\nfor = \"buildings\"\nwhen = \"kind == brewery\"\nremove = true\n";
    let mut s = Sim::new(rule(old), &Flat, 3).unwrap();
    let before = s.stage.tables[PEOPLE].count();
    s.step();
    let (t, p, h) = (s.town.as_ref().unwrap(), &s.stage.tables[PEOPLE], &s.stage.tables[HOUSES]);
    assert!(p.count() < before && p.count() > 100, "{before} people, then {}", p.count());
    assert!(h.each().all(|r| t.works(&s.stage, r).name != "brewery"));
    for r in h.each() {
        let all = &t.residents[r];
        assert!(all.iter().all(|o| p.is_live(*o as usize) && p.u(HOME)[*o as usize] == h.id(r).0));
        assert_eq!(h.u(RESIDENTS)[r] as usize, all.len());
    }
    assert!(s.events.iter().any(|e| e.name == "taken") && s.events.iter().any(|e| e.name == "died"));
    books(&s);
    days(&mut s, 0.5);
    books(&s);
    for (what, part) in [("carts\"\nremove = true", "cart"), ("people\"\nspawn = { kind = \"carts\" }", "spawn")] {
        let e = Sim::new(rule(&format!("\n[[rule]]\nfor = \"{what}\n")), &Flat, 3).err().expect(what);
        assert!(format!("{e:#}").contains(part), "{e:#}");
    }
}
/// Ohne Mühlen kein Brot: Der Satz geht der Kette nach bis zu dem, was fehlt
#[test]
fn a_town_says_what_it_lacks() {
    let t = text().replace("\"mill\", ", "");
    let mut s = Sim::new(SimDesc::read(&[("hamlet.toml".into(), t)], &[]).unwrap(), &Flat, 9).unwrap();
    days(&mut s, 5.0);
    show(&s);
    let said = skald_sim::trial::stuck(&s).expect("nothing is stuck without mills");
    println!("{said}");
    assert!(said.contains("food") && said.contains("flour") && said.contains("mill"), "{said}");
}
#[test]
fn a_fire_and_a_fever() {
    let mut s = hamlet(5, &[]);
    days(&mut s, 0.2);
    let Sim { town, stage, .. } = &mut s;
    let t = town.as_mut().unwrap();
    let h = stage.tables[HOUSES].each().find(|h| t.works(stage, *h).name == "house").unwrap();
    t.ignite(stage, h);
    let r = stage.tables[PEOPLE].each().nth(10).unwrap();
    t.fall_ill(stage, r, 0);
    let (mut fought, mut most) = (false, 0.0f32);
    for _ in 0..24 {
        days(&mut s, 1.0 / 12.0);
        let doing = s.stage.tables[PEOPLE].u(DOING);
        fought |= s.stage.tables[PEOPLE].each().any(|r| doing[r] == FIGHTS);
        most = most.max(s.series.last("sick").unwrap());
        books(&s);
    }
    println!(
        "sick: {most}, {:?}",
        s.events.iter().map(|e| &e.name[..]).filter(|n| ["fire", "saved", "burnt"].contains(n)).collect::<Vec<_>>()
    );
    assert!(fought && most > 1.0);
}
#[test]
fn the_town_does_not_care_about_cores() {
    let run = |alone| {
        skald_work::serial(alone);
        let mut s = hamlet(2, &[]);
        days(&mut s, 0.6);
        s.checksum()
    };
    assert_eq!(run(true), run(false));
}
/// Aufgeschrieben und wieder gelesen steht dieselbe Stadt da
#[test]
fn a_plan_builds_the_same_town() {
    let s = hamlet(4, &[]);
    let plan = s.town.as_ref().unwrap().plan(&s.stage);
    let whole = text();
    let bare = whole.split("[[start.road]]").next().unwrap();
    let files = [("a.toml".to_string(), bare.to_string()), ("b.toml".to_string(), plan)];
    let again = Sim::new(SimDesc::read(&files, &[]).unwrap(), &Flat, 4).unwrap();
    assert_eq!(s.stage.tables[HOUSES].count(), again.stage.tables[HOUSES].count());
    let (a, b) = (s.town.as_ref().unwrap(), again.town.as_ref().unwrap());
    assert_eq!(a.zones, b.zones);
    let long = |t: &skald_sim::Town| t.roads.live().map(|r| r.1.curve.len()).sum::<f32>();
    assert!((long(a) - long(b)).abs() < 5.0, "{} m, then {} m", long(a), long(b));
}
