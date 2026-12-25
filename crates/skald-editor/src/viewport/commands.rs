//! Befehle des Bildbereichs.
use super::{Side, Space, Tool, fly};
use crate::{action::Action, editor::Cx, theme::icons, toast::Tone};

const fn tool(
    id: &'static str,
    title: &'static str,
    keys: &'static str,
    icon: &'static str,
    run: fn(&mut Cx),
) -> Action {
    Action::new(id, title, keys, run).icon(icon).menu("Edit/Tool")
}
const fn view(id: &'static str, title: &'static str, keys: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, keys, run).menu("View")
}

pub const LIGHT: u32 = 4;
pub const ACTIONS: &[Action] = &[
    tool("tool.hand", "Hand", "", icons::HAND, |cx| cx.ed.look.tool = Tool::Hand),
    tool("tool.select", "Select", "Q", icons::CURSOR, |cx| cx.ed.look.tool = Tool::Select),
    tool("tool.move", "Move", "W", icons::ARROWS_OUT_CARDINAL, |cx| cx.ed.look.tool = Tool::Move),
    tool("tool.rotate", "Rotate", "E", icons::ARROWS_CLOCKWISE, |cx| cx.ed.look.tool = Tool::Rotate),
    tool("tool.scale", "Scale", "R", icons::RESIZE, |cx| cx.ed.look.tool = Tool::Scale),
    tool("tool.rect", "Rectangle", "", icons::BOUNDING_BOX, |cx| cx.ed.look.tool = Tool::Rect),
    tool("tool.all", "Move, rotate and scale in one", "", icons::GPS, |cx| cx.ed.look.tool = Tool::All),
    tool("tool.space", "World or local axes", "X", icons::GLOBE, |cx| {
        let s = &mut cx.ed.look.space;
        *s = if *s == Space::World { Space::Local } else { Space::World };
    })
    .gap(),
    tool("tool.brush", "Paint with models", "B", icons::PAINT_BRUSH_BROAD, |cx| {
        if cx.ed.look.craft.brush.models.is_empty() {
            super::craft::take(cx);
        }
        cx.ed.look.tool = Tool::Brush;
    }),
    tool("tool.block", "Build blocks", "N", icons::WALL, |cx| cx.ed.look.tool = Tool::Block),
    tool("tool.land", "Shape the landscape", "L", icons::MOUNTAINS, |cx| cx.ed.look.tool = Tool::Land)
        .when(|cx| cx.ed.docs.beside("land").is_some()),
    tool("tool.tiles", "Paint tiles", "T", icons::GRID_FOUR, super::craft::tiles::start).when(|cx| cx.ed.look.flat),
    tool("tool.measure", "Measure", "M", icons::RULER, |cx| cx.ed.look.tool = Tool::Measure),
    tool("tool.snap", "Snapping", "G", icons::MAGNET, |cx| cx.ed.prefs.snap ^= true).toggle(|cx| cx.ed.prefs.snap),
    tool("tool.sides", "Snap to the sides of neighbours", "Shift+G", icons::ALIGN_LEFT_SIMPLE, |cx| {
        cx.ed.prefs.snap_sides ^= true
    })
    .toggle(|cx| cx.ed.prefs.snap_sides),
    view("view.focus", "Look at the selection", "F", fly::focus)
        .icon(icons::CROSSHAIR)
        .when(|cx| !cx.ed.select.is_empty()),
    view("view.perspective", "Perspective", "Alt+G", |cx| cx.ed.look.own_view())
        .icon(icons::PERSPECTIVE)
        .toggle(|cx| cx.ed.look.side.is_none())
        .gap(),
    view("view.top", "Top", "Alt+J", |cx| fly::side(&mut cx.ed.look, Some(Side::Top)))
        .toggle(|cx| cx.ed.look.side == Some(Side::Top)),
    view("view.front", "Front", "Alt+H", |cx| fly::side(&mut cx.ed.look, Some(Side::Front)))
        .toggle(|cx| cx.ed.look.side == Some(Side::Front)),
    view("view.right", "Right", "Alt+K", |cx| fly::side(&mut cx.ed.look, Some(Side::Right)))
        .toggle(|cx| cx.ed.look.side == Some(Side::Right)),
    view("view.light", "Light only", "", |cx| cx.ed.look.debug = if cx.ed.look.debug == LIGHT { 0 } else { LIGHT })
        .icon(icons::LIGHTBULB)
        .when(|cx| !cx.ed.look.flat)
        .toggle(|cx| cx.ed.look.debug == LIGHT),
    view("view.grid", "Grid", "Alt+R", |cx| cx.ed.look.show.grid ^= true)
        .icon(icons::GRID_FOUR)
        .toggle(|cx| cx.ed.look.show.grid)
        .gap(),
    view("view.icons", "Icons of lights, sounds and zones", "Alt+I", |cx| cx.ed.look.show.icons ^= true)
        .toggle(|cx| cx.ed.look.show.icons),
    view("view.solid", "Solid tiles and bodies", "Alt+B", |cx| cx.ed.look.show.solid ^= true)
        .icon(icons::WALL)
        .when(|cx| cx.ed.look.flat)
        .toggle(|cx| cx.ed.look.show.solid),
    view("view.realtime", "Move wind, water and effects while editing", "", |cx| cx.ed.prefs.realtime ^= true)
        .toggle(|cx| cx.ed.prefs.realtime),
    keep("view.keep1", "Remember camera 1", "Ctrl+1", |cx| mark(cx, 0)),
    keep("view.keep2", "Remember camera 2", "Ctrl+2", |cx| mark(cx, 1)),
    keep("view.keep3", "Remember camera 3", "Ctrl+3", |cx| mark(cx, 2)),
    keep("view.keep4", "Remember camera 4", "Ctrl+4", |cx| mark(cx, 3)),
    keep("view.keep5", "Remember camera 5", "", |cx| mark(cx, 4)),
    keep("view.keep6", "Remember camera 6", "", |cx| mark(cx, 5)),
    keep("view.keep7", "Remember camera 7", "", |cx| mark(cx, 6)),
    keep("view.keep8", "Remember camera 8", "", |cx| mark(cx, 7)),
    keep("view.keep9", "Remember camera 9", "", |cx| mark(cx, 8)),
    keep("view.go1", "Go to camera 1", "1", |cx| go(cx, 0)).gap(),
    keep("view.go2", "Go to camera 2", "2", |cx| go(cx, 1)),
    keep("view.go3", "Go to camera 3", "3", |cx| go(cx, 2)),
    keep("view.go4", "Go to camera 4", "4", |cx| go(cx, 3)),
    keep("view.go5", "Go to camera 5", "5", |cx| go(cx, 4)),
    keep("view.go6", "Go to camera 6", "6", |cx| go(cx, 5)),
    keep("view.go7", "Go to camera 7", "7", |cx| go(cx, 6)),
    keep("view.go8", "Go to camera 8", "8", |cx| go(cx, 7)),
    keep("view.go9", "Go to camera 9", "9", |cx| go(cx, 8)),
];
const fn keep(id: &'static str, title: &'static str, keys: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, keys, run).icon(icons::BOOKMARK_SIMPLE).menu("View/Cameras")
}
fn mark(cx: &mut Cx, i: usize) {
    cx.ed.look.marks[i] = Some(cx.ed.look.cam);
    cx.ed.toasts.add(Tone::Info, format!("Camera {} remembered, press {} to come back", i + 1, i + 1));
}
fn go(cx: &mut Cx, i: usize) {
    if let Some(c) = cx.ed.look.marks[i] {
        cx.ed.look.goal = Some(c);
        cx.ed.look.own_view();
    }
}
