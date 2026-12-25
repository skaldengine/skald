//! Untere Leiste: Fehler, Hinweis zum Zustand, Zeiten und Speicher.
use crate::{
    editor::Cx,
    named::Named,
    play::Mode,
    theme::{self, icons},
};
use egui::{Align, Color32, Frame, Layout, Margin, Panel, RichText, Sense, Ui};

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let f = Frame::new().fill(theme::GAP).inner_margin(Margin { left: 10, right: 10, top: 0, bottom: 2 });
    Panel::bottom("status").exact_size(24.0).show_separator_line(false).frame(f).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            problems(ui, cx);
            waiting(ui, cx);
            let (t, c) = state(cx);
            ui.label(text(t, c));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| numbers(ui, cx));
        });
    });
}
fn text(t: impl Into<String>, c: Color32) -> RichText {
    RichText::new(t).size(11.5).color(c)
}
fn problems(ui: &mut Ui, cx: &mut Cx) {
    let (e, w) = (cx.ed.log.errors, cx.ed.log.warnings);
    let color = |n: usize, c| if n > 0 { c } else { theme::FAINT };
    let a =
        ui.add(egui::Label::new(text(format!("{} {e}", icons::X_CIRCLE), color(e, theme::BAD))).sense(Sense::click()));
    let b =
        ui.add(egui::Label::new(text(format!("{} {w}", icons::WARNING), color(w, theme::WARN))).sense(Sense::click()));
    a.says(&format!("{e} errors"));
    b.says(&format!("{w} warnings"));
    if (a | b).on_hover_text("Open the console").clicked() {
        cx.ed.show.push("console".into());
    }
}
/// Änderungen eines Agenten, die noch niemand angesehen hat
fn waiting(ui: &mut Ui, cx: &mut Cx) {
    let n = cx.ed.review.list.len();
    if n > 0 {
        let l = egui::Label::new(text(format!("{} {n} to look at", icons::ROBOT), theme::AGENT));
        if ui.add(l.sense(Sense::click())).on_hover_text("See what others changed").clicked() {
            cx.ed.show.push("review".into());
        }
    }
}
fn state(cx: &Cx) -> (String, Color32) {
    let p = &cx.ed.play;
    match p.mode {
        _ if cx.live.is_none() && p.error.is_some() => ("The game could not be loaded".into(), theme::BAD),
        _ if cx.live.is_none() => ("Loading …".into(), theme::ACCENT),
        Mode::Edit => (cx.ed.look.hint(), theme::WEAK),
        Mode::Running if p.captured => (format!("Playing  {:.1} s     Shift+F1 frees the mouse", p.time), theme::GOOD),
        Mode::Running => (format!("Playing  {:.1} s     Click into the picture to play", p.time), theme::GOOD),
        Mode::Paused => (format!("Paused at {:.1} s", p.time), theme::ACCENT),
    }
}
fn numbers(ui: &mut Ui, cx: &Cx) {
    let s = &cx.ed.stats;
    // In einem schmalen Fenster geht der Hinweis links vor
    let room = ui.available_width();
    if cx.live.is_none() || room < 150.0 {
        return;
    }
    let [used, all] = s.memory;
    if room > 360.0 {
        ui.label(text(format!("{used} of {all} MB"), theme::FAINT)).on_hover_text("Graphics memory");
    }
    let gpu = if s.gpu_ms > 0.0 { format!("GPU {:.1} ms", s.gpu_ms) } else { "GPU –".into() };
    ui.label(text(gpu, theme::WEAK)).on_hover_ui(|ui| {
        for (n, t) in &s.scopes {
            ui.label(text(format!("{t:>6.2} ms   {n}"), theme::TEXT));
        }
    });
    if room > 360.0 {
        let cpu = text(format!("CPU {:.1} ms", s.cpu_ms), theme::WEAK);
        ui.label(cpu).on_hover_text("World and drawing on the processor");
        ui.label(text(format!("Interface {:.1} ms", s.ui_ms), theme::FAINT));
    }
    ui.label(text(format!("{:.0} fps", s.fps), theme::WEAK));
}
