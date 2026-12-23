//! Allgemeine Befehle, die zu keinem Bereich gehören.
use crate::{action::Action, edits, editor::Ask, play, theme::icons};

/// Reihenfolge wie im Menü
pub const LISTS: &[&[Action]] = &[edits::FILE, FILE, edits::EDIT, play::ACTIONS, WINDOW];

const FILE: &[Action] = &[
    Action::new("file.quit", "Quit", "Ctrl+Q", |cx| cx.ed.ask(Ask::Quit)).icon(icons::SIGN_OUT).menu("File").gap(),
    Action::new("palette", "Search everything", "Ctrl+P", |cx| cx.ed.palette = Some(String::new()))
        .icon(icons::MAGNIFYING_GLASS)
        .menu("Edit")
        .gap(),
];
const WINDOW: &[Action] = &[
    Action::new("window.reset", "Default layout", "", |cx| cx.ed.show.push("=default".into()))
        .icon(icons::LAYOUT)
        .menu("Window"),
    Action::new("window.bigger", "Larger interface", "Ctrl+Plus", |cx| zoom(&mut cx.ed.prefs.zoom, 0.1)).menu("Window"),
    Action::new("window.smaller", "Smaller interface", "Ctrl+Minus", |cx| zoom(&mut cx.ed.prefs.zoom, -0.1))
        .menu("Window"),
];
fn zoom(z: &mut f32, by: f32) {
    *z = ((*z + by) * 10.0).round().clamp(6.0, 25.0) / 10.0;
}
