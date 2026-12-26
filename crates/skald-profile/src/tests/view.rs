use super::{calm, section};
use crate::{By, Frame, Group, Kind, Lane, Line, Pass, after, bars, high, list, names, place, read, rows, write};

#[test]
fn bars_stand_inside_the_bar_above_them() {
    let own = |name, depth, ms| section(name, depth, ms, 0.0);
    let f = Frame {
        sections: vec![
            own("frame", 0, 9.0),
            own("step", 1, 5.0),
            own("script", 2, 2.0),
            own("physics", 2, 1.0),
            own("draw", 1, 3.0),
            own("submit", 2, 1.0),
            own("picture", 0, 4.0),
        ],
        passes: vec![Pass { name: "geometry", ms: 4.0 }, Pass { name: "light (rt)", ms: 3.0 }],
        ..Frame::default()
    };
    let all = bars(&f);
    let from: Vec<f32> = all.iter().map(|b| b.from).collect();
    assert_eq!(from, [0.0, 0.0, 0.0, 2.0, 5.0, 5.0, 0.0, 0.0, 4.0]);
    let lanes: Vec<Lane> = all[5..].iter().map(|b| b.lane).collect();
    assert_eq!(lanes, [Lane::Main, Lane::Beside, Lane::Card, Lane::Card]);
}
#[test]
fn the_target_line_is_always_inside_the_curve() {
    assert_eq!(high(vec![], 16.0), 24.0);
    assert_eq!(high(vec![4.0; 100], 32.0), 48.0);
    assert_eq!(high(vec![40.0; 100], 16.0), 50.0);
    let mut one = vec![10.0; 99];
    one.push(900.0);
    assert!(high(one, 16.0) <= 250.0);
}
#[test]
fn the_next_stutter_comes_after_the_one_shown_and_then_the_first_again() {
    let all = [40u64, 90, 200];
    let next = |nr| after(all.iter().copied(), nr);
    assert_eq!((next(None), next(Some(40)), next(Some(41))), (Some(40), Some(90), Some(90)));
    assert_eq!((next(Some(200)), after([].into_iter(), None)), (Some(40), None));
}
#[test]
fn lines_of_scripts_stand_below_the_scripts() {
    let line = |ms| vec![Line { at: "scripts/yard.luau:12", function: "tick", ms }];
    let (a, b) = (Frame { lines: line(3.0), ..calm(5.0, 1.0, 1.0, 0.0) }, calm(1.0, 1.0, 1.0, 0.0));
    let all = list(&[&a, &b], None, By::Own);
    let k = all.iter().position(|i| i.name == "script").unwrap();
    assert_eq!((all[k].own, all[k].longest, all[k].by()), (3.0, 5.0, None));
    let l = &all[k + 1];
    assert_eq!((l.kind, l.own, l.longest), (Kind::Line("scripts/yard.luau:12"), 1.5, 3.0));
    assert_eq!(list(&[&a], None, By::Whole)[0].name, "frame");
}
#[test]
fn a_comparison_also_names_what_is_gone() {
    let was =
        Frame { sections: vec![section("frame", 0, 6.0, 0.0), section("cloth", 1, 6.0, 6.0)], ..Frame::default() };
    let now = calm(2.0, 1.0, 1.0, 0.0);
    let was = rows([&was].into_iter());
    let all = list(&[&now], Some(&was), By::Own);
    let find = |n: &str| all.iter().find(|i| i.name == n).unwrap();
    assert_eq!((find("cloth").by(), find("cloth").group), (Some(-6.0), Group::Physics));
    assert_eq!((find("script").by(), find("frame").by()), (Some(2.0), Some(-2.0)));
}
#[test]
fn recordings_are_found_again_in_their_folder() {
    let dir = std::env::temp_dir().join(format!("skald-profile-{}", std::process::id()));
    let p = place(&dir, "yard", "before");
    assert!(names(p.parent().unwrap()).is_empty());
    write(&p, &crate::Recording { game: "yard".into(), ..Default::default() }).unwrap();
    assert_eq!(names(p.parent().unwrap()), ["before"]);
    assert_eq!(read(&p).unwrap().game, "yard");
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(read(&p).unwrap_err().to_string().contains("skald perf record"));
}
