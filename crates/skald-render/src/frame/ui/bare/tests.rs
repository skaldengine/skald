use super::{super::raster::paint, *};
use crate::Sheet;
use std::sync::Arc;

fn item(kind: u32, rect: [f32; 4], color: [f32; 4]) -> UiItem {
    UiItem { kind, rect, color, color2: color, uv: [0.0, 0.0, 1.0, 1.0], ..Default::default() }
}
fn painted(v: &View) -> impl Fn(usize, usize) -> [u8; 4] + use<> {
    let (vertices, runs) = cut(v, [16.0, 8.0]);
    let mut px = vec![9; 16 * 8 * 4];
    paint(&mut px, [16, 8], (&vertices, &runs), &v.sheets, None);
    move |x, y| px[(y * 16 + x) * 4..][..4].try_into().unwrap()
}
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const NOTHING: [u8; 4] = [0; 4];

#[test]
fn two_triangles_of_a_box_neither_overlap_nor_leave_a_gap() {
    let at = painted(&View { ui: vec![item(0, [2.0, 1.0, 6.0, 5.0], [1.0, 1.0, 1.0, 0.5])], ..Default::default() });
    for (x, y) in (0..16).flat_map(|x| (0..8).map(move |y| (x, y))) {
        let inside = (2..8).contains(&x) && (1..6).contains(&y);
        assert_eq!(at(x, y), if inside { [128; 4] } else { NOTHING }, "{x} {y}");
    }
}
#[test]
fn letters_and_pictures_read_their_sheet() {
    let letters = Sheet::empty([4, 1], 1);
    letters.put([0, 0, 4, 1], &[255, 255, 0, 0]);
    let blue = Sheet::picture([1, 1], vec![0, 0, 255, 255]);
    let letter = UiItem { sheet: 1, radius: 0.1, ..item(LETTER, [0.0, 0.0, 4.0, 4.0], RED) };
    let picture = UiItem { sheet: 2, ..item(PICTURE, [8.0, 0.0, 4.0, 4.0], [1.0; 4]) };
    let missing = UiItem { sheet: 3, ..item(PICTURE, [12.0, 0.0, 4.0, 4.0], [1.0; 4]) };
    let v = View {
        ui: vec![letter, picture, missing],
        sheets: vec![Arc::new(letters), Arc::new(blue)],
        ..Default::default()
    };
    let at = painted(&v);
    assert_eq!([at(0, 1), at(3, 1), at(9, 1), at(13, 1)], [[255, 0, 0, 255], NOTHING, [0, 0, 255, 255], NOTHING]);
}
#[test]
fn a_frame_cuts_and_fades() {
    let f = UiFrame {
        m: [[1.0, 0.0, 4.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        alpha: 0.5,
        clip: [2.0, 0.0, 4.0, 8.0],
        ..Zeroable::zeroed()
    };
    let v = View {
        ui: vec![UiItem { frame: 1, ..item(0, [0.0, 0.0, 8.0, 8.0], RED) }],
        frames: vec![f],
        ..Default::default()
    };
    let at = painted(&v);
    assert_eq!([at(5, 4), at(6, 4), at(7, 4), at(8, 4)], [NOTHING, [128, 0, 0, 128], [128, 0, 0, 128], NOTHING]);
}
#[test]
fn an_edge_a_stroke_and_a_ring_are_made_of_triangles_too() {
    let half = [1.0, 0.0, 0.0, 0.5];
    let edge = UiItem { edge: 1.0, color2: [0.0, 0.0, 1.0, 1.0], ..item(7, [0.0, 0.0, 4.0, 4.0], half) };
    let stroke = UiItem { uv: [0.0, 2.0, 4.0, 2.0], param: 1.0, ..item(6, [6.0, 0.0, 4.0, 4.0], RED) };
    let ring = UiItem { radius: 1.0, param: 0.5, ..item(3, [10.0, 0.0, 6.0, 6.0], RED) };
    let at = painted(&View { ui: vec![edge, stroke, ring], ..Default::default() });
    let red = [255, 0, 0, 255];
    assert_eq!([at(0, 0), at(1, 1), at(7, 1), at(7, 3)], [[0, 0, 255, 255], [128, 0, 0, 128], red, NOTHING]);
    assert_eq!([at(14, 2), at(11, 2)], [red, NOTHING], "half a ring lies on the right");
}
