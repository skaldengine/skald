use crate::{action::Action, edits, play, shell::Order, theme::icons, tour};

pub const LISTS: &[&[Action]] = &[
    crate::projects::menu::ACTIONS,
    edits::FILE,
    crate::scenes::ACTIONS,
    crate::import::ACTIONS,
    crate::projects::settings::ACTIONS,
    crate::tabs::ACTIONS,
    FILE,
    edits::EDIT,
    crate::buttons::object::ACTIONS,
    crate::inside::ACTIONS,
    edits::objects::MAKE,
    crate::make::shapes::ACTIONS,
    crate::make::ACTIONS,
    crate::make::beside::ACTIONS,
    crate::make::steps::ACTIONS,
    crate::arrange::ACTIONS,
    crate::viewport::align::ACTIONS,
    play::ACTIONS,
    crate::together::ACTIONS,
    crate::debug::ACTIONS,
    WINDOW,
    crate::shell::windows::ACTIONS,
    tour::ACTIONS,
];

const FILE: &[Action] = &[
    Action::new("file.quit", "Quit", "Ctrl+Q", |cx| cx.ed.order(Order::Quit)).icon(icons::SIGN_OUT).menu("File").gap(),
    Action::new("palette", "Search everything", "Ctrl+P", |cx| cx.ed.palette = Some(Default::default()))
        .icon(icons::MAGNIFYING_GLASS)
        .menu("Edit")
        .gap(),
];
const WINDOW: &[Action] = &[
    Action::new("window.reset", "Default layout", "", |cx| crate::shell::windows::layout(cx, "default"))
        .icon(icons::LAYOUT)
        .menu("Window")
        .gap(),
    Action::new("window.settings", "Settings and shortcuts", "Ctrl+Comma", |cx| cx.ed.show.push("settings".into()))
        .icon(icons::GEAR_SIX)
        .menu("Edit"),
    Action::new("window.bigger", "Larger interface", "Ctrl+Plus", |cx| zoom(&mut cx.ed.prefs.zoom, 0.1)).menu("Window"),
    Action::new("window.smaller", "Smaller interface", "Ctrl+Minus", |cx| zoom(&mut cx.ed.prefs.zoom, -0.1))
        .menu("Window"),
];
fn zoom(z: &mut f32, by: f32) {
    *z = ((*z + by) * 10.0).round().clamp(6.0, 25.0) / 10.0;
}
