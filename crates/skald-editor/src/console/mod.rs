//! Die Konsole: alle Meldungen, mit Suche. Ein Klick auf `datei:zeile` öffnet die Stelle.
mod line;

use crate::named::Named;
use crate::{
    editor::Cx,
    log::{Level, Line},
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{
    Align2, Color32, FontId, Frame, Margin, RichText, ScrollArea, Sense, TextFormat, Ui, UiBuilder, text::LayoutJob,
    vec2,
};
use serde_json::{Value, json};
use std::time::UNIX_EPOCH;

pub const PANEL: PanelInfo = PanelInfo {
    id: "console",
    title: "Console",
    icon: icons::TERMINAL_WINDOW,
    help: "Messages of the engine, the scripts and the editor",
    home: Home::Bottom,
    actions: &[],
    make: || Box::new(Console { search: String::new(), info: true, input: Default::default() }),
};
struct Console {
    search: String,
    info: bool,
    input: line::Input,
}
const HIGH: f32 = 19.0;

impl Panel for Console {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!({ "info": self.info })
    }
    fn restore(&mut self, v: &Value) {
        self.info = v["info"].as_bool().unwrap_or(true);
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 4 }).show(ui, |ui| self.head(ui, cx));
        let q = self.search.to_lowercase();
        let info = self.info;
        let want = |l: &Line| (info || l.level != Level::Info) && (q.is_empty() || l.text.to_lowercase().contains(&q));
        let all = ui.available_rect_before_wrap();
        let foot = all.with_min_y(all.bottom() - 31.0);
        ui.scope_builder(UiBuilder::new().max_rect(foot), |ui| self.input.ui(ui, cx));
        let body = UiBuilder::new().max_rect(all.with_max_y(foot.top()));
        let mut open = None;
        let lines = &cx.ed.log.lines;
        let hits: Vec<usize> = (0..lines.len()).filter(|i| want(&lines[*i])).collect();
        if hits.is_empty() {
            let more = "Errors in scripts and scenes appear here";
            ui.scope_builder(body, |ui| widgets::empty(ui, icons::CHECK_CIRCLE, "No messages", more));
            return;
        }
        ui.scope_builder(body, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true);
            area.show_rows(ui, HIGH, hits.len(), |ui, range| {
                for i in range {
                    open = row(ui, &lines[hits[i]], i % 2 == 1).or(open.take());
                }
            });
        });
        if let Some(at) = open {
            crate::code::go(cx, &at);
        }
    }
}
impl Console {
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            ui.scope(|ui| {
                ui.set_width((ui.available_width() - 210.0).clamp(80.0, 420.0));
                widgets::search(ui, &mut self.search, "Search the messages");
            });
            let l = &mut cx.ed.log;
            count(ui, (icons::X_CIRCLE, "errors"), l.errors, theme::BAD);
            count(ui, (icons::WARNING, "warnings"), l.warnings, theme::WARN);
            ui.toggle_value(&mut self.info, RichText::new("Infos").size(12.0));
            if widgets::mini(ui, icons::TRASH, "Clear").clicked() {
                l.clear();
            }
        });
    }
}
fn count(ui: &mut Ui, (icon, what): (&str, &str), n: usize, c: Color32) {
    let c = if n > 0 { c } else { theme::FAINT };
    ui.label(RichText::new(format!("{icon} {n}")).size(12.5).color(c)).says(&format!("{n} {what}"));
}
/// Rückgabe: Stelle, die jemand sehen will
fn row(ui: &mut Ui, l: &Line, odd: bool) -> Option<String> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    let (icon, ink, level) = match l.level {
        Level::Error => (icons::X_CIRCLE, theme::BAD, "error"),
        Level::Warn => (icons::WARNING, theme::WARN, "warning"),
        Level::Info => (icons::INFO, theme::FAINT, "info"),
    };
    resp.named(egui::Role::Row, &l.text).holds(level);
    let g = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let fill = match (resp.hovered(), l.level, odd) {
        (true, ..) => theme::HOVER,
        (_, Level::Error, _) => theme::BAD.gamma_multiply(0.08),
        (_, _, true) => theme::STRIPE,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, fill);
    let s = l.at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let time = format!("{:02}:{:02}:{:02}", s / 3600 % 24, s / 60 % 60, s % 60);
    let left = Align2::LEFT_CENTER;
    g.text(r.left_center() + vec2(8.0, 0.0), left, icon, FontId::proportional(12.5), ink);
    g.text(r.left_center() + vec2(28.0, 0.0), left, time, FontId::monospace(11.0), theme::FAINT);
    let place = place(&l.text);
    let body = if l.level == Level::Info { theme::TEXT } else { ink };
    let t = ui.fonts_mut(|f| f.layout_job(job(l, place.as_deref(), body)));
    g.galley(egui::pos2(r.left() + 92.0, r.center().y - t.size().y / 2.0), t, body);
    let hit = resp.clicked();
    resp.context_menu(|ui| {
        if ui.button("Copy the message").clicked() {
            ui.ctx().copy_text(l.text.clone());
            ui.close();
        }
    });
    if l.text.len() > 100 || l.text.contains('\n') {
        resp.on_hover_text(RichText::new(&l.text).monospace().size(11.5));
    }
    place.filter(|_| hit)
}
/// Eine Zeile, die Stelle darin farbig
fn job(l: &Line, place: Option<&str>, body: Color32) -> LayoutJob {
    let text = l.text.replace('\n', "  ");
    let mut job = LayoutJob::default();
    let form = |c| TextFormat { font_id: FontId::monospace(11.5), color: c, ..Default::default() };
    match place.and_then(|p| text.find(p).map(|i| (i, i + p.len()))) {
        Some((a, b)) => {
            job.append(&text[..a], 0.0, form(body));
            job.append(&text[a..b], 0.0, form(theme::LINK));
            job.append(&text[b..], 0.0, form(body));
        }
        None => job.append(&text, 0.0, form(body)),
    }
    if l.times > 1 {
        job.append(&format!("  ×{}", l.times), 0.0, form(theme::ACCENT));
    }
    job.wrap = egui::text::TextWrapping::no_max_width();
    job
}
/// `scripts/boss.luau:12` irgendwo im Text
pub fn place(t: &str) -> Option<String> {
    const ENDS: [&str; 3] = [".luau", ".toml", ".slang"];
    let (at, end) = ENDS.iter().filter_map(|e| t.find(e).map(|i| (i, e))).min_by_key(|x| x.0)?;
    let part = |c: char| c.is_alphanumeric() || "/\\._-:".contains(c);
    let from = t[..at].char_indices().rev().take_while(|(_, c)| part(*c)).last().map_or(at, |x| x.0);
    let mut to = at + end.len();
    let rest = t[to..].strip_prefix(':').map(|r| r.chars().take_while(|c| c.is_ascii_digit()).count());
    to += rest.filter(|n| *n > 0).map_or(0, |n| n + 1);
    Some(t[from..to].trim_start_matches(':').into())
}

#[cfg(test)]
mod tests {
    use super::place;
    #[test]
    fn finds_places_in_messages() {
        assert_eq!(place("error in scripts/boss.luau:12: nil").unwrap(), "scripts/boss.luau:12");
        assert_eq!(place("C:\\a\\scenes\\x.toml: unknown key").unwrap(), "C:\\a\\scenes\\x.toml");
        assert!(place("nothing here").is_none());
    }
}
