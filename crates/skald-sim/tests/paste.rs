//! Kopieren und einfügen: Die Vorschau stimmt, alles ist ein Schritt, und Geld und Waren gehen auf.
use glam::Vec2;
use skald_sim::{
    Deed, Done, Flat, Sim, SimDesc,
    share::Wish,
    town::{Piece, col::*},
};

/// Eine kleine Siedlung links, rechts ist alles frei
const TEXT: &str = r#"
[ground]
area = [-200, -200, 200, 200]
cell = 4
[goods.wood]
price = 4
[recipe.wood]
makes = { wood = 2 }
[building.hut]
size = [8, 8]
homes = 4
cost = { money = 100, wood = 2 }
upkeep = 1
[building.yard]
size = [10, 10]
workers = 1
recipes = ["wood"]
store = 200
cost = { money = 50 }
[people]
start = 8
[road.lane]
width = 5
cost = 2
[zone.homes]
[[start.road]]
kind = "lane"
points = [[-160, 0], [-60, 0]]
[[start.road]]
kind = "lane"
points = [[-110, 0], [-110, 60]]
[[start.road]]
kind = "lane"
points = [[60, 0], [60, 20]]
[[start.building]]
kind = "hut"
pos = [-140, 8]
[[start.building]]
kind = "hut"
pos = [-125, 8]
[[start.building]]
kind = "yard"
pos = [-100, 40]
[[start.building]]
kind = "yard"
pos = [-80, -10]
[[start.zone]]
kind = "homes"
area = [[-160, -40], [-120, -40], [-120, -4], [-160, -4]]
"#;
fn town() -> Sim {
    let mut s = Sim::new(SimDesc::read(&[("a.toml".into(), TEXT.into())], &[]).unwrap(), &Flat, 2).unwrap();
    s.obey(Deed::Money(5000.0f64.to_bits())).unwrap();
    s
}
fn square(x: f32, z: f32, half: f32) -> Vec<Vec2> {
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|c| Vec2::new(x + c[0] * half, z + c[1] * half)).to_vec()
}
fn copy(s: &Sim, area: &[Vec2]) -> Piece {
    s.town.as_ref().unwrap().copy(&s.stage, area)
}
/// Geld, Häuser, Straßen, Zellen mit Zone, Holz in den Lagern
fn sums(s: &Sim) -> (f64, usize, usize, usize, f32) {
    let t = s.town.as_ref().unwrap();
    let h = &s.stage.tables[HOUSES];
    let wood = h.each().map(|r| h.f(t.list.stock(0))[r]).sum();
    (t.books.money, h.count(), t.roads.live().count(), t.zones.iter().filter(|z| **z > 0).count(), wood)
}
fn same(a: (f64, usize, usize, usize, f32), b: (f64, usize, usize, usize, f32)) {
    assert!((a.0 - b.0).abs() < 0.01 && (a.4 - b.4).abs() < 0.01, "{a:?} {b:?}");
    assert_eq!((a.1, a.2, a.3), (b.1, b.2, b.3));
}
#[test]
fn a_quarter_moves_as_one_step() {
    let mut s = town();
    let p = copy(&s, &square(-110.0, 0.0, 70.0));
    assert_eq!((p.buildings.len(), p.zones.len()), (4, 1));
    // Die Kreuzung hat die lange Straße geteilt
    assert_eq!(p.roads.len(), 3);
    for yaw in [0.0, 90.0] {
        let before = sums(&s);
        let t = s.town.as_ref().unwrap().try_paste(&s.stage, &p, Vec2::new(90.0, -100.0), yaw).unwrap();
        assert!(t.ok(), "{}", t.why);
        assert_eq!((t.fits(), &t.goods[..]), ((7, 7), &[(0, 4.0)][..]));
        assert_eq!(t.upkeep, 2.0);
        let w = Wish::Paste { piece: p.clone(), at: [90.0, -100.0], yaw };
        // Vier Häuser, drei Straßen, eine Zone
        assert_eq!(s.grant(&w).unwrap(), Done::Many(8));
        let after = sums(&s);
        assert!((before.0 - after.0 - t.money as f64).abs() < 0.01, "{} {}", before.0 - after.0, t.money);
        assert_eq!((after.1, after.2), (before.1 + 4, before.2 + 3));
        assert!((before.4 - after.4 - 4.0).abs() < 1e-3);
        // Noch einmal an dieselbe Stelle geht nicht
        assert!(s.grant(&w).is_err());
        s.grant(&Wish::Undo).unwrap();
        same(sums(&s), before);
        s.grant(&Wish::Redo).unwrap();
        same(sums(&s), after);
        s.grant(&Wish::Undo).unwrap();
        same(sums(&s), before);
    }
    (0..500).for_each(|_| s.step());
}
#[test]
fn what_stands_in_the_way_is_left_out() {
    let mut s = town();
    let p = copy(&s, &square(-110.0, 0.0, 70.0));
    // Hier steht schon ein Haus
    let at = [90.0, -100.0];
    s.grant(&Wish::Road { kind: "lane".into(), points: vec![[40.0, -112.0], [80.0, -112.0]] }).unwrap();
    s.grant(&Wish::Build { kind: "yard".into(), at: [62.0, -103.0], yaw: 0.0 }).unwrap();
    let t = s.town.as_ref().unwrap().try_paste(&s.stage, &p, at.into(), 0.0).unwrap();
    let (fits, all) = t.fits();
    assert!(t.ok() && fits < all, "{} {fits} of {all}", t.why);
    let n = s.stage.tables[HOUSES].count();
    s.grant(&Wish::Paste { piece: p.clone(), at, yaw: 0.0 }).unwrap();
    assert_eq!(s.stage.tables[HOUSES].count() - n, t.houses.iter().filter(|h| h.ok()).count());
    // Zu teuer: Dann gar nichts
    s.obey(Deed::Money(120.0f64.to_bits())).unwrap();
    let before = sums(&s);
    let why = s.grant(&Wish::Paste { piece: p.clone(), at: [90.0, 100.0], yaw: 0.0 }).unwrap_err().to_string();
    assert!(why.contains("costs"), "{why}");
    same(sums(&s), before);
    // Außerhalb und Unbekanntes
    s.obey(Deed::Money(5000.0f64.to_bits())).unwrap();
    let far = Piece { zones: vec![], ..p.clone() };
    assert!(s.grant(&Wish::Paste { piece: far, at: [500.0, 0.0], yaw: 0.0 }).is_err());
    let mut odd = p;
    odd.buildings[0].kind = "castle".into();
    let why = s.grant(&Wish::Paste { piece: odd, at, yaw: 0.0 }).unwrap_err().to_string();
    assert!(why.contains("castle"), "{why}");
    assert!(copy(&s, &square(0.0, 150.0, 20.0)).is_empty());
}
#[test]
fn a_step_that_was_too_dear_can_be_done_again_later() {
    let mut s = town();
    s.grant(&Wish::Build { kind: "yard".into(), at: [-100.0, -10.0], yaw: 0.0 }).unwrap();
    let after = sums(&s);
    s.grant(&Wish::Undo).unwrap();
    s.obey(Deed::Money(1.0f64.to_bits())).unwrap();
    let why = s.grant(&Wish::Redo).unwrap_err().to_string();
    assert!(why.contains("costs"), "{why}");
    s.obey(Deed::Money(5000.0f64.to_bits())).unwrap();
    s.grant(&Wish::Redo).unwrap();
    assert_eq!(sums(&s).1, after.1);
}
