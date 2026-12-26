use super::{finish, glow, paint, ui};
use crate::UiItem;
use bytemuck::Zeroable;
use skald_draw::Format;

#[test]
fn every_browser_can_carry_out_the_passes_of_a_2d_scene() {
    let scenes = [Format::Rgba16F, Format::Rg11b10F].map(|f| paint::scene(f).unwrap());
    let rest = [paint::emit(), glow::add(), finish::display(), ui::pass()].map(|p| p.unwrap());
    let small = glow::passes().unwrap().into_iter().chain(finish::passes().unwrap());
    let count = scenes.into_iter().chain(rest).chain(small).map(|p| p.jobs()).sum::<usize>();
    assert_eq!(count, 6 + 6 + 3 + 1 + 1 + 1 + 4 + 3);
}
#[test]
fn the_interface_is_cut_where_another_sheet_begins() {
    let item = |sheet| UiItem { sheet, ..Zeroable::zeroed() };
    let cut = |all: &[u32]| ui::runs(&all.iter().map(|s| item(*s)).collect::<Vec<_>>());
    assert_eq!(cut(&[0, 0, 2, 0, 2]), [(0, 5, 2)]);
    assert_eq!(cut(&[1, 0, 2, 2, 1]), [(0, 2, 1), (2, 2, 2), (4, 1, 1)]);
    assert!(cut(&[]).is_empty());
}
