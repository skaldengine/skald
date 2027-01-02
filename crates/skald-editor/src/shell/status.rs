use crate::{
    editor::Cx,
    named::Named,
    play::Mode,
    theme::{self, icons},
};
use egui::{
    Align, Color32, Frame, Label, Layout, Margin, Panel, RichText, Sense, Ui,
    text::{LayoutJob, TextFormat},
};

const SIZE: f32 = 12.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let f = Frame::new().fill(theme::gap()).inner_margin(Margin { left: 14, right: 14, top: 0, bottom: 2 });
    Panel::bottom("status").exact_size(26.0).show_separator_line(false).frame(f).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            problems(ui, cx);
            waiting(ui, cx);
            match state(cx) {
                Some((t, c)) => ui.label(text(t, c)),
                None => ui.add(Label::new(hands(cx.ed.look.hands())).truncate()),
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| numbers(ui, cx));
        });
    });
}
fn text(t: impl Into<String>, c: Color32) -> RichText {
    RichText::new(t).size(SIZE).color(c)
}
fn hands(all: &[[&str; 2]]) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (nr, [key, does]) in all.iter().enumerate() {
        let gap = if nr > 0 { "   " } else { "" };
        job.append(&format!("{gap}{key}"), 0.0, TextFormat::simple(theme::bold(SIZE), theme::text()));
        job.append(&format!(" {does}"), 0.0, TextFormat::simple(theme::body(SIZE), theme::weak()));
    }
    job
}
fn problems(ui: &mut Ui, cx: &mut Cx) {
    let (e, w) = (cx.ed.log.errors, cx.ed.log.warnings);
    let color = |n: usize, c| if n > 0 { c } else { theme::faint() };
    let a = ui.add(Label::new(text(format!("{} {e}", icons::X_CIRCLE), color(e, theme::bad()))).sense(Sense::click()));
    let b = ui.add(Label::new(text(format!("{} {w}", icons::WARNING), color(w, theme::warn()))).sense(Sense::click()));
    a.says(&format!("{e} errors"));
    b.says(&format!("{w} warnings"));
    if (a | b).on_hover_text("Open the console").clicked() {
        cx.ed.show.push("console".into());
    }
}
fn waiting(ui: &mut Ui, cx: &mut Cx) {
    let n = cx.ed.review.waits();
    if n > 0 {
        let l = Label::new(text(format!("{} {n} to look at", icons::ROBOT), theme::agent()));
        if ui.add(l.sense(Sense::click())).on_hover_text("See what others changed").clicked() {
            cx.ed.show.push("review".into());
        }
    }
}
fn state(cx: &Cx) -> Option<(String, Color32)> {
    let p = &cx.ed.play;
    if let Some(at) = cx.ed.debug.place() {
        return Some((format!("Stopped at {at}"), theme::accent()));
    }
    Some(match p.mode {
        _ if cx.live.is_none() && p.error.is_some() => ("The game could not be loaded".into(), theme::bad()),
        _ if cx.live.is_none() => ("Loading …".into(), theme::accent()),
        Mode::Edit => (cx.ed.look.hint.clone()?, theme::weak()),
        Mode::Running if p.captured => {
            (format!("Playing  {:.1} s     Shift+F1 frees the mouse", p.time), theme::good())
        }
        Mode::Running => (format!("Playing  {:.1} s     Click into the picture to play", p.time), theme::good()),
        Mode::Paused => (format!("Paused at {:.1} s", p.time), theme::accent()),
    })
}
fn numbers(ui: &mut Ui, cx: &Cx) {
    let s = &cx.ed.stats;
    let room = ui.available_width();
    if cx.live.is_none() || room < 150.0 {
        return;
    }
    let [used, all] = s.memory;
    if room > 360.0 {
        ui.label(text(format!("{used} of {all} MB"), theme::faint())).on_hover_text("Graphics memory");
    }
    let gpu = if s.gpu_ms > 0.0 { format!("GPU {:.1} ms", s.gpu_ms) } else { "GPU –".into() };
    ui.label(text(gpu, theme::weak())).on_hover_ui(|ui| {
        if let Some(t) = s.drawn.line() {
            ui.label(text(t, theme::bright()));
        }
        for (n, t) in &s.scopes {
            ui.label(text(format!("{t:>6.2} ms   {n}"), theme::text()));
        }
    });
    if room > 360.0 {
        let cpu = text(format!("CPU {:.1} ms", s.cpu_ms), theme::weak());
        ui.label(cpu).on_hover_text("World and drawing on the processor");
        ui.label(text(format!("Interface {:.1} ms", s.ui_ms), theme::faint()));
    }
    ui.label(text(format!("{:.0} fps", s.fps), theme::weak()));
}
