use super::*;
use crate::{desc::LandDesc, land::Land, land::Sources, tile::Key};

fn dig(dug: &Dug, d: Dig) -> Done {
    dug.dig(&d, &Rooms::free(&d), &|_| 10.0).expect("something changes")
}
#[test]
fn a_hole_is_as_deep_as_asked_and_round_about_nothing_moves() {
    // Mitten auf der Ecke von vier Stücken
    let d = Dig::new(Vec2::new(8.0, -8.0), 3.0, 1.0);
    let one = dig(&Dug::default(), d);
    assert!((one.dug.at(d.at) + 1.0).abs() < 0.01, "{}", one.dug.at(d.at));
    assert_eq!(one.dug.len(), 4);
    assert_eq!(one.dug.at(d.at + Vec2::X * (d.reach() + STEP)), 0.0);
    assert!(one.dug.bare(d.at) == 1.0 && one.dug.bare(d.at + 9.0) == 0.0);
    // Eine solche Mulde fasst ein Drittel ihres Zylinders
    assert!((one.volume - 9.42).abs() < 1.5, "{}", one.volume);
    // Zu beiden Seiten einer Naht liegt dasselbe
    for k in -20..20 {
        let p = Vec2::new(8.0, -8.0 + k as f32 * 0.13);
        assert!((one.dug.at(p - Vec2::X * 1e-3) - one.dug.at(p + Vec2::X * 1e-3)).abs() < 0.01, "{k}");
    }
    let two = dig(&one.dug, Dig { depth: -1.0, ..d });
    assert!((one.volume + two.volume).abs() < 0.02 && two.dug.at(d.at).abs() < 0.01, "filled up again");
}
#[test]
fn a_crater_has_a_wall_and_a_floor_is_even() {
    let d = Dig { rim: 0.3, ..Dig::new(Vec2::ZERO, 4.0, 2.0) };
    let c = dig(&Dug::default(), d).dug;
    let high = (0..24).map(|k| c.at(Vec2::from_angle(k as f32) * 4.3)).fold(0.0, f32::max);
    assert!((0.3..1.0).contains(&high), "{high}");
    let d = Dig { flat: 0.6, level: Some(10.5), ..Dig::new(Vec2::ZERO, 4.0, 5.0) };
    let c = dig(&c, d).dug;
    for p in [Vec2::ZERO, Vec2::new(2.0, 1.0), Vec2::new(-1.0, 2.0)] {
        assert!((c.at(p) - 0.5).abs() < 0.01, "{p} {}", c.at(p));
    }
}
#[test]
fn nobody_digs_deeper_than_the_ground_allows() {
    let d = Dig::new(Vec2::ZERO, 2.0, 3.0);
    let hard = Rooms::new(&d, |_| [0.5, 1.0]);
    let one = Dug::default().dig(&d, &hard, &|_| 0.0).unwrap();
    assert!((one.dug.at(Vec2::ZERO) + 0.5).abs() < 0.01);
    assert!(one.dug.dig(&Dig::new(Vec2::ZERO, 0.5, 3.0), &hard, &|_| 0.0).is_none(), "nothing is left");
    assert!(Dug::default().dig(&d, &Rooms::new(&d, |_| [9.0, 0.0]), &|_| 0.0).is_none(), "a road stays");
}
#[test]
fn changes_are_found_and_shared_pieces_are_not() {
    let a = dig(&Dug::default(), Dig::new(Vec2::splat(4.0), 2.0, 1.0)).dug;
    let b = dig(&a, Dig::new(Vec2::splat(100.0), 2.0, 1.0)).dug;
    let far = |all: Vec<Area>| all.iter().all(|r| r.0.x > 90.0) && !all.is_empty();
    assert!(far(a.changes(&b)) && far(b.changes(&a)) && a.changes(&a.clone()).is_empty());
    assert!(b.meets(Vec2::splat(-50.0), Vec2::splat(5.0)) && !b.meets(Vec2::splat(20.0), Vec2::splat(80.0)));
    assert_eq!(b.areas().len(), b.len());
}
#[test]
fn it_survives_a_save() {
    let a = dig(&Dug::default(), Dig { rim: 0.2, ..Dig::new(Vec2::new(-30.0, 7.0), 9.0, 4.0) }).dug;
    let mut b = Dug::default();
    a.pack(3).iter().for_each(|p| b.unpack(p).unwrap());
    assert!(a == b && a.pack(3).len() == a.len().div_ceil(3));
    assert!(b.unpack(b"nonsense").is_err() && b.unpack(&[]).is_err());
}
#[test]
fn tiles_show_the_hole_and_what_lies_under_the_grass() {
    let text = "size = 256\nbase = 20\n[[ground]]\nname = \"meadow\"\nunder = \"earth\"\nmaterial = { set = \"g\" }\n\
        [[ground]]\nname = \"earth\"\ndig = 2\nmaterial = { set = \"e\" }\n";
    let d = LandDesc::parse(&[("a.toml".into(), text.into())]).unwrap();
    let land = Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap();
    let hole = Dig { flat: 0.5, ..Dig::new(Vec2::new(7.0, 7.0), 3.0, 1.0) };
    let dug = Dug::default().dig(&hole, &land.rooms(&hole), &|_| 20.0).unwrap().dug;
    let key = Key::at(hole.at, 0, land.desc.cell);
    let (old, new) = (land.tile(key, false), land.tile_dug(key, false, Some(&dug)));
    assert!((old.lo - 20.0).abs() < 1e-3 && (new.lo - 19.0).abs() < 0.02, "{} {}", old.lo, new.lo);
    assert!(old.v.iter().all(|c| c.ground == 15) && new.v.iter().any(|c| c.ground == 15 << 4));
    assert_eq!((land.kind_on(hole.at, Some(&dug)), land.kind_on(hole.at, None)), ("earth", "meadow"));
}
