mod line;
mod pick;

use crate::named::Named;
use crate::{
    editor::{Ask, Cx},
    log::{Level, Line, Origin},
    panel::{Home, Panel, PanelInfo},
    play::Mode,
    theme::{self, icons, widgets},
};
use egui::{
    Align2, Color32, FontId, Frame, Margin, Rect, RichText, ScrollArea, Sense, TextFormat, Ui, UiBuilder,
    text::LayoutJob, vec2,
};
use pick::Want;
use serde_json::{Value, json};
use std::time::UNIX_EPOCH;

pub const PANEL: PanelInfo = PanelInfo {
    id: "console",
    title: "Console",
    icon: icons::TERMINAL_WINDOW,
    help: "Messages of the engine, the scripts and the editor",
    home: Home::Bottom,
    actions: &[],
    make: || Box::new(Console::default()),
};
#[derive(Default)]
struct Console {
    want: Want,
    of: Option<(Want, u64, usize)>,
    hits: Vec<(usize, u32)>,
    input: line::Input,
}
const LEVELS: [(Level, &str, &str); 3] = [
    (Level::Error, "errors", icons::X_CIRCLE),
    (Level::Warn, "warnings", icons::WARNING),
    (Level::Info, "info", icons::INFO),
];
const HIGH: f32 = 19.0;
const NARROW: f32 = 460.0;

impl Panel for Console {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        let shown = LEVELS.map(|(l, name, _)| (name.to_string(), json!(!self.want.hide.contains(&l))));
        Value::Object(shown.into_iter().collect())
    }
    fn restore(&mut self, v: &Value) {
        let hidden = LEVELS.iter().filter(|(_, name, _)| v[name] == json!(false));
        self.want.hide = hidden.map(|l| l.0).collect();
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 4 }).show(ui, |ui| self.head(ui, cx));
        self.want.merge = cx.ed.prefs.merge;
        let now = Some((self.want.clone(), cx.ed.log.count, cx.ed.log.lines.len()));
        if self.of != now {
            self.hits = self.want.pick(&cx.ed.log.lines);
            self.of = now;
        }
        let all = ui.available_rect_before_wrap();
        let foot = all.with_min_y(all.bottom() - 31.0);
        ui.scope_builder(UiBuilder::new().max_rect(foot), |ui| self.input.ui(ui, cx));
        let body = UiBuilder::new().max_rect(all.with_max_y(foot.top()));
        let (mut open, mut fix) = (None, None);
        let (lines, packages) = (&cx.ed.log.lines, &cx.ed.projects.packages);
        let hits = &self.hits;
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
                    let l = &lines[hits[i].0];
                    let (line, clicked) = row(ui, l, hits[i].1, i % 2 == 1);
                    open = clicked.or(open.take());
                    let repair = packages.repair(&l.text).filter(|_| !packages.is_busy());
                    let side = line.shrink2(vec2(6.0, 0.0));
                    fix = repair.filter(|r| r.in_row(ui, side, i)).or(fix.take());
                }
            });
        });
        if let Some(repair) = fix {
            repair.press(cx);
        } else if let Some(at) = open {
            crate::code::go(cx, &at);
        }
    }
}
impl Console {
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let narrow = ui.available_width() < NARROW;
        if narrow {
            widgets::search(ui, &mut self.want.search, "Search the messages");
        }
        ui.horizontal_wrapped(|ui| {
            if !narrow {
                ui.scope(|ui| {
                    ui.set_width((ui.available_width() - 330.0).clamp(80.0, 420.0));
                    widgets::search(ui, &mut self.want.search, "Search the messages");
                });
            }
            let l = &cx.ed.log;
            for ((level, name, icon), n) in LEVELS.into_iter().zip([l.errors, l.warnings, l.infos]) {
                self.count(ui, level, name, icon, n);
            }
            self.who(ui, cx);
            let p = &mut cx.ed.prefs;
            let merge = theme::icon(icons::STACK_SIMPLE);
            if widgets::tool(ui, true, p.merge, merge, "Put equal messages into one line", 26.0).clicked() {
                p.merge ^= true;
            }
            let pause = theme::icon(icons::PAUSE_CIRCLE);
            if widgets::tool(ui, true, p.pause_on_error, pause, "Pause the game on an error", 26.0).clicked() {
                p.pause_on_error ^= true;
            }
            if widgets::mini(ui, icons::TRASH, "Clear").clicked() {
                cx.ed.log.clear();
            }
        });
    }
    fn count(&mut self, ui: &mut Ui, level: Level, name: &str, icon: &str, n: usize) {
        let hidden = self.want.hide.iter().position(|l| *l == level);
        let ink = match level {
            _ if n == 0 || hidden.is_some() => theme::faint(),
            Level::Error => theme::bad(),
            Level::Warn => theme::warn(),
            Level::Info => theme::text(),
        };
        let text = RichText::new(format!("{icon} {n}")).size(12.5).color(ink);
        let tip = format!("{} the {name}", if hidden.is_some() { "Show" } else { "Hide" });
        let b = ui.selectable_label(hidden.is_none(), text);
        b.named(egui::Role::Button, &format!("{n} {name}")).on(hidden.is_none());
        if b.on_hover_text(tip).clicked() {
            match hidden {
                Some(k) => {
                    self.want.hide.remove(k);
                }
                None => self.want.hide.push(level),
            }
        }
    }
    fn who(&mut self, ui: &mut Ui, cx: &Cx) {
        let title = self.want.who.as_ref().map_or("Everybody", Origin::title).to_string();
        let b = ui.menu_button(RichText::new(format!("{}  {title}", icons::USER)).size(12.0), |ui| {
            let mut all: Vec<Option<Origin>> = cx.ed.log.lines.iter().map(|l| Some(l.who.clone())).collect();
            all.push(None);
            all.sort();
            all.dedup();
            for who in all {
                let name = who.as_ref().map_or("Everybody", Origin::title).to_string();
                if ui.selectable_label(self.want.who == who, name).clicked() {
                    self.want.who = who;
                    ui.close();
                }
            }
        });
        b.response.named(egui::Role::Button, "Only messages of").holds(&title);
        b.response.on_hover_text("Only messages of");
    }
}
pub fn watch(cx: &mut Cx) {
    let failed = std::mem::take(&mut cx.ed.log.failed);
    if failed && cx.ed.prefs.pause_on_error && cx.ed.play.mode == Mode::Running {
        cx.ed.ask(Ask::Pause(true));
        cx.ed.bring(&["console"]);
    }
}
fn row(ui: &mut Ui, l: &Line, times: u32, odd: bool) -> (Rect, Option<String>) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    let (icon, ink, level) = match l.level {
        Level::Error => (icons::X_CIRCLE, theme::bad(), "error"),
        Level::Warn => (icons::WARNING, theme::warn(), "warning"),
        Level::Info => (icons::INFO, theme::faint(), "info"),
    };
    resp.named(egui::Role::Row, &l.text).holds(level);
    let g = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let fill = match (resp.hovered(), l.level, odd) {
        (true, ..) => theme::hover(),
        (_, Level::Error, _) => theme::bad().gamma_multiply(0.08),
        (_, _, true) => theme::stripe(),
        _ => Color32::TRANSPARENT,
    };
    theme::back(&g, r, fill);
    let s = l.at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let time = format!("{:02}:{:02}:{:02}", s / 3600 % 24, s / 60 % 60, s % 60);
    let left = Align2::LEFT_CENTER;
    g.text(r.left_center() + vec2(8.0, 0.0), left, icon, FontId::proportional(12.5), ink);
    let from = if r.width() < NARROW { 28.0 } else { 92.0 };
    if from > 28.0 {
        g.text(r.left_center() + vec2(28.0, 0.0), left, &time, FontId::monospace(11.0), theme::faint());
    }
    let place = place(&l.text);
    let body = if l.level == Level::Info { theme::text() } else { ink };
    let t = ui.fonts_mut(|f| f.layout_job(job(l, times, place.as_deref(), body, r.width() - from - 8.0)));
    let whole = !t.elided && !l.text.contains('\n');
    g.galley(egui::pos2(r.left() + from, r.center().y - t.size().y / 2.0), t, body);
    let hit = resp.clicked();
    resp.context_menu(|ui| {
        if ui.button("Copy the message").clicked() {
            ui.ctx().copy_text(l.text.clone());
            ui.close();
        }
    });
    if !whole {
        resp.on_hover_text(RichText::new(format!("{time}\n{}", l.text)).monospace().size(11.5));
    }
    (r, place.filter(|_| hit))
}
fn job(l: &Line, times: u32, place: Option<&str>, body: Color32, width: f32) -> LayoutJob {
    let text = l.text.replace('\n', "  ");
    let mut job = LayoutJob::default();
    let form = |c| TextFormat { font_id: FontId::monospace(11.5), color: c, ..Default::default() };
    if times > 1 {
        job.append(&format!("×{times}  "), 0.0, form(theme::accent()));
    }
    match place.and_then(|p| text.find(p).map(|i| (i, i + p.len()))) {
        Some((a, b)) => {
            job.append(&text[..a], 0.0, form(body));
            job.append(&text[a..b], 0.0, form(theme::link()));
            job.append(&text[b..], 0.0, form(body));
        }
        None => job.append(&text, 0.0, form(body)),
    }
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(20.0));
    job
}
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
