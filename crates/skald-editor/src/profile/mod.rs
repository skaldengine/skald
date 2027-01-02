mod chart;
mod files;
mod flame;
mod head;
mod state;
mod table;
#[cfg(test)]
mod tests;
mod why;

use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Color32, Rect, Ui, UiBuilder};
use skald_profile::{Group, Lane, Section};

pub use skald_profile::{Frame, Pass, Recording, Tape, WAIT};
pub use state::{Profile, Source};

pub const PANEL: PanelInfo = PanelInfo {
    id: "profile",
    title: "Profiler",
    icon: icons::CHART_LINE,
    help: "Where the time of a frame goes, and why the game stutters",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Profiler),
};
const ACTIONS: &[Action] = &[
    Action::new("profile.hold", "Stop or continue the profiler", "", |cx| cx.ed.profile.hold())
        .icon(icons::PAUSE)
        .toggle(|cx| cx.ed.profile.pick.is_some()),
    Action::new("profile.next", "Show the next stutter", "", |cx| cx.ed.profile.skip())
        .icon(icons::SKIP_FORWARD)
        .when(|cx| !cx.ed.profile.shown().stutters.is_empty()),
    Action::new("profile.mark", "Compare from now on", "", |cx| cx.ed.profile.mark())
        .icon(icons::BOOKMARK_SIMPLE)
        .toggle(|cx| cx.ed.profile.was.is_some()),
    Action::new("profile.target", "Switch the target between 60 and 30 pictures a second", "", |cx| {
        cx.ed.profile.switch_target();
    })
    .icon(icons::TARGET),
    Action::new("profile.save", "Save the recording of the profiler …", "", files::ask_name)
        .icon(icons::FLOPPY_DISK)
        .when(|cx| !cx.ed.profile.shown().frames.is_empty()),
    Action::new("profile.open", "Open a recording in the profiler …", "", files::ask_open).icon(icons::FOLDER_OPEN),
    Action::new("profile.compare", "Compare with a recording …", "", files::ask_compare).icon(icons::SCALES),
];

pub fn simple(ms: f32, parts: &[(&'static str, f32)], passes: Vec<Pass>, card_ms: f32) -> Frame {
    let all = parts.iter().map(|p| p.1).sum();
    let mut sections = vec![Section { name: "frame", depth: 0, calls: 1, ms: all, own_ms: 0.0 }];
    sections.extend(parts.iter().map(|&(name, ms)| Section { name, depth: 1, calls: 1, ms, own_ms: ms }));
    Frame { ms, sections, passes, card_ms, ..Default::default() }
}

const INKS: [Color32; 10] = [
    Color32::from_rgb(0xd9, 0x8c, 0x5f),
    Color32::from_rgb(0x7f, 0xb5, 0x7a),
    Color32::from_rgb(0xb9, 0x86, 0xc9),
    Color32::from_rgb(0xc9, 0x74, 0x86),
    Color32::from_rgb(0x9c, 0xa8, 0x68),
    Color32::from_rgb(0x5f, 0xb5, 0xb0),
    Color32::from_rgb(0xd1, 0xb2, 0x5a),
    Color32::from_rgb(0x6a, 0x9f, 0xd8),
    Color32::from_rgb(0xa5, 0xa5, 0xad),
    Color32::from_rgb(0x8d, 0x93, 0xc4),
];
fn tint(lane: Lane, group: Group, name: &str) -> Color32 {
    if lane != Lane::Card {
        return INKS[group as usize];
    }
    let h = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    INKS[((h >> 32) % 8) as usize]
}

struct Profiler;
impl Panel for Profiler {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let p = &mut cx.ed.profile;
        p.awake = 3;
        if let Some(l) = &cx.live {
            let card = l.gpu.map(|g| g.limits.name.as_str());
            p.know(&cx.ed.game, card, l.a.info.fps);
        }
        head::ui(ui, cx);
        let p = &mut cx.ed.profile;
        if p.shown().frames.is_empty() {
            let more = "It fills as soon as the picture moves: play the scene, or turn on the realtime view";
            return widgets::empty(ui, icons::CHART_LINE, "Nothing measured yet", more);
        }
        let mut go = why::ui(ui, p);
        let all = ui.available_rect_before_wrap();
        let (left, right) = all.split_left_right_at_x(all.right() - (all.width() * 0.4).clamp(330.0, 560.0));
        let (top, low) = left.split_top_bottom_at_y(left.top() + (left.height() * 0.45).clamp(60.0, 220.0));
        let at = |r: Rect| UiBuilder::new().max_rect(r);
        ui.scope_builder(at(top), |ui| chart::ui(ui, p));
        ui.scope_builder(at(low), |ui| flame::ui(ui, p));
        let line = ui.scope_builder(at(right), |ui| table::ui(ui, p)).inner;
        go = line.or(go);
        if let Some(at) = go {
            crate::code::go(cx, &at);
        }
    }
}
