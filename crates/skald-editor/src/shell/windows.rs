use super::Order;
use crate::{action::Action, editor::Cx, theme::icons};

const fn window(id: &'static str, title: &'static str, icon: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, "", run).icon(icon)
}
pub const ACTIONS: &[Action] = &[
    window("window.scene", "Go to the scene", icons::PERSPECTIVE, |cx| cx.ed.bring(&["viewport"])),
    window("window.game", "Go to the game", icons::GAME_CONTROLLER, |cx| cx.ed.bring(&["game", "viewport"])),
    window("window.inspector", "Go to the inspector", icons::SLIDERS_HORIZONTAL, |cx| cx.ed.bring(&["inspector"])),
    window("window.hierarchy", "Go to the hierarchy", icons::TREE_STRUCTURE, |cx| cx.ed.bring(&["outline"])),
    window("window.files", "Go to the files", icons::FOLDER_OPEN, |cx| cx.ed.bring(&["library"])),
    window("window.animation", "Go to the animation", icons::PERSON_SIMPLE_RUN, |cx| cx.ed.bring(&["clips"])),
    window("window.profiler", "Go to the profiler", icons::GAUGE, |cx| cx.ed.bring(&["profile"])),
    window("window.versions", "Go to the versions", icons::GIT_BRANCH, |cx| cx.ed.bring(&["versions", "history"])),
    window("window.console", "Go to the console", icons::TERMINAL_WINDOW, |cx| cx.ed.bring(&["console"])),
    window("window.full", "Fill the screen with this window", icons::ARROWS_OUT, |cx| cx.ed.order(Order::Full))
        .menu("Window")
        .gap(),
    window("window.side_by_side", "Layout with scene and game side by side", icons::COLUMNS, |cx| {
        layout(cx, "side_by_side")
    }),
    window("window.small", "Layout for a small screen", icons::LAPTOP, |cx| layout(cx, "small")),
];
pub fn layout(cx: &mut Cx, id: &str) {
    cx.ed.prefs.layout_free = false;
    cx.ed.order(Order::Layout(id.into()));
}
