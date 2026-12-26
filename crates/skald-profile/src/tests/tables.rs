use super::{calm, section};
use crate::{Frame, Group, Lane, Recording, changes, compare, rows, shares};

#[test]
fn a_part_that_did_not_run_counts_as_nothing() {
    let mut twice = calm(2.0, 1.0, 1.0, 0.0);
    twice.sections.push(section("physics", 2, 9.0, 9.0));
    let all = [twice, Frame { ms: 1.0, sections: vec![section("frame", 0, 1.0, 1.0)], ..Frame::default() }];
    let r = rows(all.iter());
    let find = |path: &str| r.iter().find(|r| r.path == path).unwrap();
    assert_eq!((find("step/script").mean, find("step/script").longest), (1.0, 2.0));
    assert_eq!((find("draw/physics").mean, find("step/physics").mean), (4.5, 0.5));
    assert_eq!((find("geometry").lane, find("geometry").mean), (Lane::Card, 2.0));
}
#[test]
fn a_picture_drawn_beside_the_game_has_its_own_lane() {
    let mut f = calm(2.0, 1.0, 1.0, 0.0);
    f.sections.extend([section("picture", 0, 9.0, 1.0), section("record", 1, 8.0, 8.0)]);
    assert_eq!((f.main().len(), f.beside().len(), f.work()), (6, 2, 9.0));
    assert!(rows([f].iter()).iter().any(|r| r.lane == Lane::Beside && r.path == "record"));
}
#[test]
fn every_part_belongs_to_a_group() {
    let all = [
        section("frame", 0, 20.0, 1.0),
        section("step", 1, 8.0, 1.0),
        section("characters", 2, 5.0, 2.0),
        section("poses", 3, 3.0, 3.0),
        section("script", 2, 2.0, 2.0),
        section("draw", 1, 11.0, 1.0),
        section("characters", 2, 4.0, 4.0),
        section("streaming", 2, 3.0, 3.0),
        section(crate::WAIT, 2, 3.0, 3.0),
    ];
    let s = shares(&all);
    let of = |g: Group| s[g as usize].1;
    assert_eq!((of(Group::Animation), of(Group::Scripts), of(Group::Picture)), (5.0, 2.0, 5.0));
    assert_eq!((of(Group::Loading), of(Group::Waiting), of(Group::World), of(Group::Rest)), (3.0, 3.0, 1.0, 1.0));
    assert_eq!(s.iter().map(|s| s.1).sum::<f32>(), 20.0);
}
#[test]
fn comparing_shows_the_largest_change_first() {
    let (a, b) = (vec![calm(5.0, 1.0, 1.0, 9.0); 4], vec![calm(2.0, 1.5, 1.0, 9.0); 4]);
    let c = changes(&rows(a.iter()), &rows(b.iter()));
    let script = c.iter().find(|c| c.path == "step/script").unwrap();
    assert_eq!((script.was, script.now, script.by()), (5.0, 2.0, -3.0));
    let r = |frames| Recording { frames, ..Recording::default() };
    let v = compare(&r(a), &r(b));
    assert_eq!(v["frame_ms"][2], -2.5);
    assert_eq!(v["parts"][0][1], "step/script");
    assert!(v["hint"].is_null());
}
