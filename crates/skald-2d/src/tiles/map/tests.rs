use super::*;
use crate::{Paper, solid::Form, tiles::*};
fn map(rows: &str) -> TileMap {
    let d: SetDesc = toml::from_str(
        "size = 16\n[tile.rock]\nkey = '#'\nsolid = true\n[tile.up]\nkey = '/'\nsolid = '/'\njoins = ['rock']\n\
         [tile.thin]\nkey = '-'\nsolid = true\none_way = true\n",
    )
    .unwrap();
    let set = Arc::new(TileSet::build("a", &d, [Some(Paper::new(16, 16)), None, None]).unwrap());
    TileMap::parse(&MapDesc { rows: rows.into(), ..Default::default() }, set, 16.0).unwrap().0
}
#[test]
fn rows_start_at_the_top() {
    let m = map("\n#..\n###\n");
    assert_eq!((m.w, m.h), (3, 2));
    assert_eq!([m.name_at(0, 1), m.name_at(1, 1), m.name_at(2, 0)], [Some("rock"), None, Some("rock")]);
    assert_eq!(m.find(Vec2::new(0.5, 1.5)), (0, 1));
}
#[test]
fn only_what_was_changed_differs() {
    let first = map("#..\n###");
    let mut m = first.clone();
    assert!(m.since(&first).is_empty());
    m.set(1, 1, Some("thin")).unwrap();
    m.set(2, 0, None).unwrap();
    m.set(0, 0, Some("rock")).unwrap();
    assert_eq!(m.since(&first), [(2, 0, None), (1, 1, Some("thin"))]);
    assert_eq!(first.name_at(2, 0), Some("rock"), "the copy changed with it");
}
#[test]
fn neighbours_merge_into_large_boxes() {
    let s = solids(&map("....\n####\n####\n####"));
    assert_eq!(s.len(), 1);
    assert_eq!((s[0].min, s[0].max), (Vec2::ZERO, Vec2::new(4.0, 3.0)));
    let s = solids(&map("--.\n../\n###"));
    assert_eq!(s.iter().map(|s| s.one_way).collect::<Vec<_>>(), [false, true, false]);
    assert_eq!(s[2].form, Form::Slope(0.0, 1.0));
}
#[test]
fn the_outline_has_no_inner_edges() {
    let e = edges(&map("....\n.##.\n.##.\n...."));
    assert_eq!(e.len(), 4, "{e:?}");
    assert!(e.iter().all(|e| (e[1] - e[0]).length() == 2.0));
    // Eine Schräge neben einem Block: unten, links nichts, schräg, rechts am Block weiter
    let e = edges(&map("....\n./#.\n...."));
    let long: f32 = e.iter().map(|e| (e[1] - e[0]).length()).sum();
    assert!((long - (2.0 + 1.0 + 1.0 + 2f32.sqrt())).abs() < 1e-4, "{e:?}");
    assert_eq!(triangles(&map("--\n##").shades(0)).len(), 6);
}
#[test]
fn things_stand_on_the_lower_edge() {
    let set = map("#").set;
    let things = [("o".to_string(), "coin".to_string())].into();
    let d = MapDesc { rows: "o.\n##".into(), things, ..Default::default() };
    let (m, s) = TileMap::parse(&d, set, 16.0).unwrap();
    assert_eq!((s, m.count()), (vec![('o', Vec2::new(0.5, 1.0))], 2));
}
