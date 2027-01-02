use super::{
    files,
    state::{Profile, Source},
};
use crate::{
    action,
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, RichText, Role, Ui};
use skald_profile::Frame;

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        let p = &cx.ed.profile;
        let held = p.pick.is_some();
        let (icon, tip) = if held { (icons::PLAY, "Continue") } else { (icons::PAUSE, "Stop and look at this frame") };
        button(ui, cx, "profile.hold", icon, tip, false);
        button(ui, cx, "profile.next", icons::SKIP_FORWARD, "Show the next stutter", false);
        let tip = "Remember these times and show what changes against them from now on";
        let on = cx.ed.profile.was.is_some();
        button(ui, cx, "profile.mark", icons::BOOKMARK_SIMPLE, tip, on);
        ui.separator();
        source(ui, cx);
        against(ui, cx);
        button(ui, cx, "profile.save", icons::FLOPPY_DISK, "Save this recording as a file", false);
        button(ui, cx, "profile.open", icons::FOLDER_OPEN, "Open a recording from a file", false);
        ui.separator();
        target(ui, &mut cx.ed.profile);
        numbers(ui, &cx.ed.profile);
    });
    ui.add_space(2.0);
}
fn button(ui: &mut Ui, cx: &mut Cx, id: &str, icon: &str, tip: &str, down: bool) {
    let Some(a) = action::find(id) else { return };
    if widgets::tool(ui, (a.on)(cx), down, theme::icon(icon), tip, 26.0).clicked() {
        (a.run)(cx);
    }
}
fn source(ui: &mut Ui, cx: &mut Cx) {
    let shown = cx.ed.profile.source.title().to_string();
    let mut wish = None;
    let list = ComboBox::from_id_salt("shown").width(110.0).selected_text(&shown).icon(widgets::caret);
    let list = list.show_ui(ui, |ui| {
        let p = &cx.ed.profile;
        let last = p.last.as_ref().map(|_| Source::Last);
        for s in [Source::Now].into_iter().chain(last).chain(p.names.iter().cloned().map(Source::File)) {
            if ui.selectable_label(p.source == s, s.title()).clicked() {
                wish = Some(s);
            }
        }
    });
    list.response.named(Role::ComboBox, "Recording").holds(&shown);
    if list.response.clicked() {
        files::look(cx.ed);
    }
    match wish {
        Some(Source::File(n)) => files::open(cx.ed, &n),
        Some(s) => cx.ed.profile.show(s),
        None => {}
    }
}
fn against(ui: &mut Ui, cx: &mut Cx) {
    let name = cx.ed.profile.was.as_ref().map(|w| w.name.clone());
    let text = name.as_ref().map_or("Compare with …".into(), |n| format!("against {n}"));
    let mut wish: Option<Option<Source>> = None;
    let list = ComboBox::from_id_salt("against").width(130.0).selected_text(&text).icon(widgets::caret);
    let list = list.show_ui(ui, |ui| {
        let p = &cx.ed.profile;
        if ui.selectable_label(name.is_none(), "Nothing").clicked() {
            wish = Some(None);
        }
        let last = p.last.as_ref().map(|_| Source::Last);
        for s in last.into_iter().chain(p.names.iter().cloned().map(Source::File)) {
            if ui.selectable_label(name.as_deref() == Some(s.title()), s.title()).clicked() {
                wish = Some(Some(s));
            }
        }
    });
    list.response.named(Role::ComboBox, "Compare with").holds(name.as_deref().unwrap_or("Nothing"));
    if list.response.clicked() {
        files::look(cx.ed);
    }
    match wish {
        Some(Some(Source::File(n))) => files::compare(cx.ed, &n),
        Some(Some(s)) => {
            if let Some(r) = cx.ed.profile.last.clone() {
                files::with(cx.ed, s.title(), &r);
            }
        }
        Some(None) => cx.ed.profile.compare(None),
        None => {}
    }
}
fn target(ui: &mut Ui, p: &mut Profile) {
    let text = format!("{:.0} fps", 1000.0 / p.target_ms());
    let b = ui.button(RichText::new(format!("{}  {text}", icons::TARGET)).size(12.0));
    b.named(Role::Button, "Target").holds(&text);
    if b.on_hover_text("The speed you want: 60 or 30 pictures a second. The curve has a line for it").clicked() {
        p.switch_target();
    }
}
fn numbers(ui: &mut Ui, p: &Profile) {
    let all = p.listed();
    let mean = |of: fn(&Frame) -> f32| all.iter().map(|f| of(f)).sum::<f32>() / all.len().max(1) as f32;
    let (ms, work, card) = (mean(|f| f.ms), mean(Frame::work), mean(|f| f.card_ms));
    if all.is_empty() {
        return;
    }
    let one = |t: &str, ms: f32| format!("{t} {ms:.1} ms");
    let fps = format!("{:.0} fps", 1000.0 / ms.max(0.01));
    let text = [one("Frame", ms), fps, one("Processor", work), one("Card", card)].join("    ");
    ui.label(RichText::new(text).size(12.0).color(theme::bright()));
    let n = p.shown().stutters.len();
    let more = match (n, work > card) {
        (0, true) => "the processor takes longer".to_string(),
        (0, false) => "the graphics card takes longer".to_string(),
        (1, _) => "1 stutter".to_string(),
        (n, _) => format!("{n} stutters"),
    };
    let ink = if n > 0 { theme::warn() } else { theme::weak() };
    ui.label(RichText::new(format!("   {more}")).size(12.0).color(ink));
}
