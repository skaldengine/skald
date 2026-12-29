use super::*;

const RIGHT: [[f32; 4]; 1] = [[1.0, 0.0, 0.0, 0.0]];

fn straight(width: f32, far: f32) -> Sight {
    let d = WaterDesc { path: vec![[-1000.0, 0.0, 0.0, width], [1000.0, 0.0, 0.0, width]], far, ..Default::default() };
    Sight::new(&d, &d.rows())
}
fn along(p: &Piece) -> (u32, u32) {
    (p.first, p.first + p.squares[1] * p.step[1])
}

#[test]
fn a_river_has_no_gaps_whether_near_or_far() {
    let s = straight(4.0, 0.0);
    let all = s.pieces(Vec3::Y, None);
    let mut at = 0;
    for p in &all {
        assert_eq!(along(p).0, at);
        assert_eq!(p.squares[0] * p.step[0], COLS as u32 - 1);
        at = along(p).1;
    }
    assert!((s.rows as u32 - 1..s.rows as u32 + 15).contains(&at), "{at} of {}", s.rows);
    let squares = all.iter().map(|p| p.squares[0] * p.squares[1]).sum::<u32>();
    assert!(squares * 6 < s.rows as u32 * 60, "{squares}");
}
#[test]
fn a_small_river_near_the_camera_keeps_every_row() {
    let near =
        |s: &Sight| s.pieces(Vec3::Y, None).iter().find(|p| along(p).0 <= 5000 && 5000 < along(p).1).unwrap().step;
    assert_eq!(near(&straight(6.0, 0.0)), [1, 1]);
    assert_eq!(near(&straight(23.0, 0.0)), [1, 1]);
    assert_eq!(near(&straight(30.0, 0.0)), [1, 2]);
    assert_eq!(near(&straight(100.0, 0.0)), [1, 8]);
}
#[test]
fn only_the_seen_stretches_of_a_river_are_drawn() {
    let s = straight(4.0, 0.0);
    let half = s.pieces(Vec3::Y, Some(&RIGHT));
    assert!((4980..=5000).contains(&along(&half[0]).0), "{half:?}");
    assert!(s.seen(Vec3::Y, &RIGHT) && !s.seen(Vec3::Y, &[[1.0, 0.0, 0.0, -1100.0]]));
}
#[test]
fn a_river_ends_where_it_is_told_to() {
    let s = straight(4.0, 100.0);
    let all = s.pieces(Vec3::Y, None);
    let (from, to) = (along(&all[0]).0, along(&all[all.len() - 1]).1);
    assert!((4480..=4500).contains(&from) && (5500..=5520).contains(&to), "{from} {to}");
    assert!(!s.is_beyond(Vec3::Y) && s.is_beyond(Vec3::new(0.0, 0.0, 300.0)));
}
#[test]
fn rapids_keep_their_rows_longer() {
    let path = vec![[0.0, 8.0, -20.0, 40.0], [0.0, 8.0, -10.0, 40.0], [0.0, 0.0, -9.0, 40.0], [0.0, 0.0, 30.0, 40.0]];
    let d = WaterDesc { path, ..Default::default() };
    let s = Sight::new(&d, &d.rows());
    let steps: Vec<_> = s.pieces(Vec3::Z * -10.0, None).iter().map(|p| p.step[1]).collect();
    assert!(steps.contains(&1) && steps.contains(&2), "{steps:?}");
    assert!(s.pieces(Vec3::X * 500.0, None).iter().any(|p| p.step == [1, 4]));
}
#[test]
fn a_lake_behind_the_camera_is_not_seen() {
    let lake = |x, far| WaterDesc { pos: Vec3::new(x, 0.0, 0.0), size: [10.0; 2], far, ..Default::default() };
    let seen = |x| Sight::new(&lake(x, 0.0), &[]).seen(Vec3::ZERO, &RIGHT);
    assert!(seen(20.0) && seen(-5.5) && !seen(-20.0));
    let beyond = |x| Sight::new(&lake(x, 50.0), &[]).is_beyond(Vec3::ZERO);
    assert!(!beyond(40.0) && beyond(70.0));
}
