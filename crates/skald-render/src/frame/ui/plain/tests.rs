use super::*;

const SIZE: [f32; 2] = [200.0, 100.0];

fn item(kind: u32, sheet: u32) -> UiItem {
    UiItem { kind, sheet, rect: [20.0, 10.0, 40.0, 30.0], uv: [0.0, 0.0, 1.0, 1.0], soft: 2.0, ..Zeroable::zeroed() }
}
fn frame(m: [[f32; 3]; 3]) -> UiFrame {
    UiFrame { m, alpha: 0.5, clip: [20.0, 10.0, 40.0, 40.0], ..Zeroable::zeroed() }
}
fn on_screen(c: &Corner) -> [f32; 2] {
    [0, 1].map(|n| (c.pos[n] / c.pos[3] + 1.0) * 0.5 * SIZE[n])
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (0..2).all(|n| (a[n] - b[n]).abs() < 1e-3)
}

#[test]
fn a_draw_call_ends_where_the_kind_or_the_picture_changes() {
    let ui = [(0, 0), (2, 0), (1, 0), (1, 0), (4, 1), (4, 2), (8, 0), (4, 2), (5, 0), (7, 0), (0, 0)];
    let v = View { ui: ui.map(|(k, s)| item(k, s)).into(), ..Default::default() };
    let (corners, runs) = cut(&v, SIZE, &|i| if i.kind == FONT { 9 } else { i.sheet * 10 });
    let got: Vec<_> = runs.iter().map(|r| (r.step, r.tex, r.first, r.count)).collect();
    assert_eq!(got, [(0, 0, 0, 2), (2, 9, 2, 2), (3, 10, 4, 1), (3, 20, 5, 2), (6, 0, 7, 1), (0, 0, 8, 1)]);
    assert_eq!(corners.len(), 9 * 4, "shaders of the game and pictures that are missing are left out");
}
#[test]
fn a_box_has_room_for_its_soft_edge_and_a_letter_has_none() {
    let [a, _, c, _] = corners_of(&item(7, 0), None, None, SIZE);
    assert!(near(on_screen(&a), [17.0, 7.0]) && near(on_screen(&c), [63.0, 43.0]));
    assert_eq!((a.q, c.q), ([-3.0, -3.0], [43.0, 33.0]));
    let [a, _, c, _] = corners_of(&item(LETTER, 1), None, None, SIZE);
    assert!(near(on_screen(&a), [20.0, 10.0]) && near(on_screen(&c), [60.0, 40.0]));
    assert_eq!((a.uv, c.uv, c.scale[0]), ([0.0; 2], [1.0; 2], 1.0));
}
#[test]
fn a_frame_moves_cuts_and_says_how_large_a_pixel_is() {
    let twice = frame([[2.0, 0.0, 5.0], [0.0, 2.0, 7.0], [0.0, 0.0, 1.0]]);
    let [a, _, c, _] = corners_of(&item(LETTER, 1), Some(&twice), None, SIZE);
    assert!(near(on_screen(&a), [45.0, 27.0]) && near(on_screen(&c), [125.0, 87.0]));
    assert!((a.scale[0] - 0.5).abs() < 1e-5 && a.more[2] == 0.5);
    assert!(a.clip.iter().all(|v| *v >= 0.0) && c.clip[2] < 0.0 && c.clip[3] == 0.0);
    let turned = frame([[0.0, -1.0, 90.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    assert!((corners_of(&item(LETTER, 1), Some(&turned), None, SIZE)[0].scale[0] - 1.0).abs() < 1e-5);
    let far = frame([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 4.0]]);
    let far = corners_of(&item(LETTER, 1), Some(&far), None, SIZE);
    assert!(near(on_screen(&far[2]), [15.0, 10.0]) && (far[2].scale[0] - 4.0).abs() < 1e-4);
}
#[test]
fn a_small_picture_reads_a_small_level() {
    let level = |s| corners_of(&item(PICTURE, 1), None, Some(s), SIZE)[0].scale[1];
    assert_eq!((level([40.0, 30.0]), level([160.0, 120.0]), level([10.0, 10.0])), (0.0, 2.0, 0.0));
}
