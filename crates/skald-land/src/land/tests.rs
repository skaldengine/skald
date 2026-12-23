use super::*;
use crate::desc::LandDesc;
use glam::Vec3Swizzles;

pub(crate) const VALLEY: &str = r#"
size = 1024
seed = 7
base = 40
[[layer]]
kind = "mountains"
height = 260
size = 700
[[layer]]
kind = "erosion"
[[layer]]
kind = "lake"
name = "tarn"
at = [150, 120]
depth = 6
radius = 60
[[layer]]
kind = "river"
name = "brook"
from = [-250, -380]
width = [3, 9]
[[layer]]
kind = "rough"
[[spline]]
name = "road"
kind = "road"
rows = """
-450 200
-100 250
 420 180
"""
surface = "asphalt"
paint = "gravel"
[[ground]]
name = "meadow"
material = { set = "grass" }
[[ground]]
name = "rock"
material = { set = "rock" }
where = { slope = [36, 90] }
[[ground]]
name = "gravel"
material = { set = "gravel" }
"#;
pub(crate) fn valley() -> Land {
    make(VALLEY, None)
}
/// Ein Fach im Speicher
#[derive(Default)]
pub(crate) struct Shelf(std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>);
impl Keep for Shelf {
    fn get(&self, n: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(n).cloned()
    }
    fn put(&self, n: &str, b: &[u8]) {
        self.0.lock().unwrap().insert(n.into(), b.into());
    }
}
fn make(t: &str, keep: Option<&dyn Keep>) -> Land {
    let d = LandDesc::parse(&[("valley.toml".into(), t.into())]).unwrap();
    Land::new(d, &Sources { read: &|n| anyhow::bail!("no file {n}"), keep }).unwrap()
}

#[test]
fn a_whole_valley() {
    let l = valley();
    let brook = &l.line("brook").unwrap().way;
    // Wasser fließt nie bergauf, und sein Bett liegt darunter
    let run: Vec<_> = brook.points().collect();
    assert!(run.windows(2).all(|w| w[1].pos.y <= w[0].pos.y + 1e-3));
    for s in run.iter().step_by(20) {
        let bed = l.height(s.pos.xz(), 0.25, Use::Walk);
        assert!(bed < s.pos.y - 0.2, "bed {bed} water {} at {}", s.pos.y, s.pos);
    }
    let lake = &l.lakes[0];
    assert!(lake.deepest > 3.0 && lake.area > 2000.0, "{lake:?}");
    let mid = (lake.lo + lake.hi) * 0.5;
    assert_eq!(l.water(mid), Some(lake.level));
    // Auf der Straße steht man auf der Straße, und sie ist nirgends zu steil
    let road = l.line("road").unwrap();
    for s in road.way.points().step_by(40) {
        assert!(s.grade.abs() < 0.13, "{}", s.grade);
        let bridge = road.bridges.iter().any(|b| {
            s.pos.is_finite()
                && road.way.nearest(s.pos.xz()).s > b[0] - 3.0
                && road.way.nearest(s.pos.xz()).s < b[1] + 3.0
        });
        let h = l.height(s.pos.xz(), 0.25, Use::Walk);
        assert!(bridge || (h - s.pos.y).abs() < 0.05, "{h} {}", s.pos);
    }
    let p = road.way.at(30.0).pos.xz();
    assert_eq!(l.kind_at(p), "road");
}
#[test]
fn the_edge_is_continuous_and_the_horizon_is_there() {
    let l = valley();
    let far = |x: f32, z: f32| l.height(Vec2::new(x, z), 1.0, Use::Walk);
    for k in 0..40 {
        let z = k as f32 * 20.0 - 400.0;
        let row: Vec<f32> = [508.0, 510.0, 511.0, 511.9, 512.1, 513.0, 514.0, 516.0].map(|x| far(x, z)).into();
        println!("{z} {row:.2?} {:?}", l.line("brook").unwrap().way.nearest(Vec2::new(512.0, z)));
        // Nicht steiler als innen ein paar Meter weiter
        let step = (row[3] - row[4]).abs();
        assert!(step < 0.5 + (row[2] - row[3]).abs().max((row[4] - row[5]).abs()), "{z} {row:?}");
    }
    let far: Vec<f32> = (0..50).map(|k| l.height(Vec2::new(5000.0, k as f32 * 150.0), 8.0, Use::Draw)).collect();
    let (lo, hi) = (far.iter().copied().fold(f32::MAX, f32::min), far.iter().copied().fold(f32::MIN, f32::max));
    assert!(hi - lo > 40.0, "{lo} {hi}");
}
#[test]
fn a_stored_land_is_the_same() {
    let s = Shelf::default();
    let (a, b) = (make(VALLEY, Some(&s)), make(VALLEY, Some(&s)));
    assert_eq!(s.0.lock().unwrap().len(), 1);
    assert_eq!(a.field, b.field);
    for k in 0..60 {
        let p = Vec2::new(k as f32 * 19.0 - 600.0, k as f32 * 7.0 - 200.0);
        assert!((a.height(p, 0.25, Use::Walk) - b.height(p, 0.25, Use::Walk)).abs() < 0.02, "{p}");
    }
    let other = make(&VALLEY.replace("height = 260", "height = 261"), Some(&s));
    assert_ne!(other.hash, a.hash);
}
#[test]
fn a_stored_land_is_the_same_outside_too() {
    // Die Ebene liegt so hoch wie der Boden vor dem See, und zu den Hügeln gab es den Fluss noch nicht
    let text = r#"
size = 512
base = 40
[[layer]]
kind = "plateau"
at = [0, 0]
radius = 2000
[[layer]]
kind = "hills"
height = 60
where = { near = { river = 900 } }
[[layer]]
kind = "lake"
name = "tarn"
at = [0, 0]
radius = 60
depth = 8
[[layer]]
kind = "river"
name = "brook"
from = [-230, -200]
to = [230, -180]
"#;
    let s = Shelf::default();
    let (a, b) = (make(text, Some(&s)), make(text, Some(&s)));
    for k in 0..40 {
        let p = Vec2::from_angle(k as f32 * 0.157) * 900.0;
        let (y, again) = (a.height(p, 0.5, Use::Walk), b.height(p, 0.5, Use::Walk));
        assert!((y - again).abs() < 0.02, "{p}: {y} {again}");
    }
}
#[test]
fn a_brook_ends_in_the_river_it_meets() {
    // Quer über den Bach hinweg, falls ihn niemand aufhält
    let river = |name: &str, from: &str, to: &str, width: &str| {
        format!("[[layer]]\nkind = \"river\"\nname = \"{name}\"\nfrom = {from}\nto = {to}\nwidth = {width}\n")
    };
    let brook = river("brook", "[-400, 0]", "[400, 20]", "[8, 12]");
    let rill = river("rill", "[0, -300]", "[10, 300]", "[2, 3]");
    let land = make(&format!("size = 1024\nbase = 40\n{brook}{rill}"), None);
    let (brook, rill) = (land.line("brook").unwrap(), land.line("rill").unwrap());
    let end = rill.way.points().last().unwrap().pos;
    let n = brook.way.nearest(end.xz());
    assert!(n.away < 6.0, "{n:?}");
    let there = brook.way.at(n.s).pos;
    assert!((there.y - end.y).abs() < 0.4, "{} {}", there.y, end.y);
    assert!(land.height(there.xz(), 0.25, Use::Walk) < there.y - 0.3, "the bed is filled up");
}
#[test]
fn a_lake_on_a_slope_has_banks() {
    let lake = "[[layer]]\nkind = \"lake\"\nname = \"tarn\"\nat = [0, 0]\nradius = 70\ndepth = 8\n";
    let stones = "[[layer]]\nkind = \"rough\"\nheight = 3\nsize = 30\n";
    // Ein Hang mit einem halben Meter auf den Meter
    let slope = "[[layer]]\nkind = \"tilt\"\nangle = 180\nheight = 500\n";
    let l = make(&format!("size = 1024\nbase = 40\n{slope}{lake}{stones}"), None);
    let level = l.lakes[0].level;
    assert!(l.height(Vec2::new(0.0, -200.0), 1.0, Use::Walk) > level + 60.0, "no slope");
    for k in 0..36 {
        let dir = Vec2::from_angle(k as f32 * 0.1745);
        for m in 0..130 {
            let (a, b) = (dir * m as f32, dir * (m + 1) as f32);
            let (y, up) = (l.height(a, 1.0, Use::Walk), l.height(b, 1.0, Use::Walk));
            assert!((up - y).abs() < 1.9, "a wall at {a}: {y} {up}");
            // Bergab, hinter dem Damm, darf der Boden wieder tiefer liegen
            let far = l.shore.as_ref().unwrap().linear(a) > 5.0;
            assert!(far || l.water(a).is_some() || y > level - 0.35, "dry ground below the water at {a}: {y} {level}");
        }
    }
}
#[test]
fn rain_falls_beyond_the_edge_too() {
    let l = valley();
    let f = l.far.as_ref().expect("the valley has erosion");
    assert!(f.covers(Vec2::splat(l.desc.size * 0.5 + l.desc.horizon)));
    // Der Regen macht aus Nadeln Berge
    let steep = (0..f.v.len()).filter(|i| f.slope(f.place(i % f.n, i / f.n)).length() > 1.2).count();
    assert!((steep as f32) < f.v.len() as f32 * 0.02, "{steep} of {}", f.v.len());
}
