//! Wo die Zeit bleibt: die letzten Bilder als Kurve, ein Bild als Zeitachse, alle Teile als Tabelle.
//! Gemessen wird nur, solange der Bereich zu sehen ist.
mod chart;
mod flame;
mod table;

use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Color32, Rect, RichText, Ui, UiBuilder};
use std::collections::{HashMap, VecDeque};

pub const PANEL: PanelInfo = PanelInfo {
    id: "profile",
    title: "Profiler",
    icon: icons::CHART_LINE,
    help: "Where the time of a frame goes, on the processor and on the graphics card",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Profiler),
};
const ACTIONS: &[Action] = &[
    Action::new("profile.hold", "Stop or continue the profiler", "", |cx| {
        let p = &mut cx.ed.profile;
        p.pick = if p.pick.is_none() { p.last() } else { None };
    })
    .icon(icons::PAUSE)
    .toggle(|cx| cx.ed.profile.pick.is_some()),
    Action::new("profile.mark", "Compare from now on", "", |cx| cx.ed.profile.mark()).icon(icons::BOOKMARK_SIMPLE),
];

/// Name des Teils, in dem der Prozessor nur auf Karte und Bildschirm wartet. Er zählt nicht als Arbeit
pub const WAIT: &str = "waiting for the card";

/// Ein benannter Teil eines Bildes. Was in ihm steckt, folgt direkt mit größerer Tiefe
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub depth: u8,
    pub ms: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub nr: u64,
    /// Von diesem Bild bis zum nächsten
    pub ms: f32,
    pub cpu: Vec<Part>,
    /// Durchgänge der Grafikkarte, einer nach dem anderen. Sie gehören zum Bild davor
    pub gpu: Vec<Part>,
    pub gpu_ms: f32,
}
impl Frame {
    pub fn cpu_ms(&self) -> f32 {
        self.cpu.iter().filter(|p| p.depth == 0 && p.name != WAIT).map(|p| p.ms).sum()
    }
}
/// So viele Bilder bleiben: bei 60 je Sekunde zehn Sekunden
const KEEP: usize = 600;

#[derive(Default)]
pub struct Profile {
    pub frames: VecDeque<Frame>,
    count: u64,
    /// Angehalten auf diesem Bild
    pick: Option<u64>,
    /// Mittlere Zeiten, mit denen verglichen wird
    base: Option<HashMap<String, f32>>,
    /// Bild, bei dem der Vergleich begann
    since: u64,
    awake: u8,
    /// Sortiert nach der längsten statt der mittleren Zeit
    by_longest: bool,
}
impl Profile {
    /// Soll das Programm dieses Bild messen?
    pub fn wants(&self) -> bool {
        self.awake > 0 && self.pick.is_none()
    }
    /// Einmal je Bild vor der Oberfläche
    pub fn rest(&mut self) {
        self.awake = self.awake.saturating_sub(1);
    }
    pub fn push(&mut self, mut f: Frame) {
        self.count += 1;
        f.nr = self.count;
        if self.frames.len() == KEEP {
            self.frames.pop_front();
        }
        self.frames.push_back(f);
    }
    fn last(&self) -> Option<u64> {
        self.frames.back().map(|f| f.nr)
    }
    /// Das gewählte Bild, sonst das jüngste
    fn shown(&self) -> Option<&Frame> {
        let hit = self.pick.and_then(|n| self.frames.iter().find(|f| f.nr == n));
        hit.or(self.frames.back())
    }
    fn mark(&mut self) {
        let old = self.base.take();
        self.since = self.count;
        if old.is_none() {
            self.base = Some(table::means(self.frames.iter()).into_iter().map(|r| (r.key(), r.mean)).collect());
        }
    }
}

/// Gleiche Namen haben immer dieselbe Farbe
fn ink(name: &str) -> Color32 {
    if name == WAIT {
        return theme::WEAK;
    }
    const ALL: [(u8, u8, u8); 10] = [
        (0x6a, 0x9f, 0xd8),
        (0xd9, 0x8c, 0x5f),
        (0x7f, 0xb5, 0x7a),
        (0xb9, 0x86, 0xc9),
        (0xd1, 0xb2, 0x5a),
        (0x5f, 0xb5, 0xb0),
        (0xc9, 0x74, 0x86),
        (0x8d, 0x93, 0xc4),
        (0x9c, 0xa8, 0x68),
        (0xb3, 0x91, 0x78),
    ];
    let h = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let (r, g, b) = ALL[((h >> 32) % ALL.len() as u64) as usize];
    Color32::from_rgb(r, g, b)
}

struct Profiler;
impl Panel for Profiler {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        cx.ed.profile.awake = 3;
        head(ui, cx);
        if cx.ed.profile.frames.is_empty() {
            let more = "It fills as soon as the picture moves: play the scene, or turn on the realtime view";
            return widgets::empty(ui, icons::CHART_LINE, "Nothing measured yet", more);
        }
        let all = ui.available_rect_before_wrap();
        let (left, right) = all.split_left_right_at_x(all.right() - (all.width() * 0.38).clamp(280.0, 520.0));
        let (top, low) = left.split_top_bottom_at_y(left.top() + (left.height() * 0.5).clamp(60.0, 220.0));
        let mut part = |r: Rect, f: fn(&mut Ui, &mut Profile)| {
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| f(ui, &mut cx.ed.profile));
        };
        part(top, chart::ui);
        part(low, flame::ui);
        part(right, table::ui);
    }
}
fn head(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        let p = &mut cx.ed.profile;
        let held = p.pick.is_some();
        let (icon, tip) = if held { (icons::PLAY, "Continue") } else { (icons::PAUSE, "Stop and look at this frame") };
        if widgets::mini(ui, icon, tip).clicked() {
            p.pick = if held { None } else { p.last() };
        }
        let on = p.base.is_some();
        let tip = "Remember these times and show what changes against them from now on";
        if widgets::tool(ui, true, on, theme::icon(icons::BOOKMARK_SIMPLE), tip, 26.0).clicked() {
            p.mark();
        }
        ui.separator();
        if let Some(f) = p.shown() {
            let one = |t: &str, ms: f32| format!("{t} {ms:.1} ms");
            let fps = 1000.0 / f.ms.max(0.01);
            let all =
                [one("Frame", f.ms), format!("{fps:.0} fps"), one("Processor", f.cpu_ms()), one("Card", f.gpu_ms)];
            ui.label(RichText::new(all.join("    ")).size(12.0).color(theme::BRIGHT));
            let slow = if f.cpu_ms() > f.gpu_ms { "the processor" } else { "the graphics card" };
            ui.label(RichText::new(format!("   {slow} takes longer")).size(12.0).color(theme::WEAK));
        }
        if let (true, Some(l)) = (cx.ed.play.on(), &cx.live) {
            let n = l.game.world.borrow().entities.len();
            ui.label(RichText::new(format!("   {n} things")).size(12.0).color(theme::WEAK));
        }
    });
    ui.add_space(2.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn frame(ms: f32, parts: &[(&str, u8, f32)]) -> Frame {
        let part = |p: &(&str, u8, f32)| Part { name: p.0.into(), depth: p.1, ms: p.2 };
        Frame { ms, cpu: parts.iter().map(part).collect(), gpu_ms: 1.0, ..Default::default() }
    }
    #[test]
    fn a_stopped_profiler_keeps_its_frame() {
        let mut p = Profile { awake: 1, ..Default::default() };
        (0..KEEP + 5).for_each(|k| p.push(frame(k as f32, &[])));
        assert_eq!((p.frames.len(), p.shown().unwrap().ms), (KEEP, KEEP as f32 + 4.0));
        p.pick = Some(100);
        assert!(!p.wants());
        assert_eq!(p.shown().unwrap().nr, 100);
    }
    #[test]
    fn parts_inside_parts_count_once() {
        let parts = [("step", 0, 3.0), ("script", 1, 2.0), ("draw", 0, 1.0), (WAIT, 0, 5.0)];
        assert_eq!(frame(9.0, &parts).cpu_ms(), 4.0);
    }
}
