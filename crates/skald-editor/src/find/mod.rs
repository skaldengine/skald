//! Text in allen Dateien des Spiels: Szenen, Skripte, Gespräche, Shader, auch in dem, was noch nicht gespeichert ist.
//! Ein Klick führt zum Ding, zum Bereich, der die Datei bearbeitet, oder in den Texteditor.
mod scan;

pub use scan::list;

use crate::named::Named;
use crate::{
    action::Action,
    editor::{Ask, Cx},
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{
    Align2, Color32, FontId, Frame, Margin, RichText, ScrollArea, Sense, TextFormat, Ui, text::LayoutJob, vec2,
};
use scan::{Found, Hit, Query, scan};
use skald_edit::{Item, Kind};
use std::{
    collections::{HashMap, HashSet},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub const PANEL: PanelInfo = PanelInfo {
    id: "find",
    title: "Find",
    icon: icons::LIST_MAGNIFYING_GLASS,
    help: "Text in all scenes, scripts, dialogues and shaders of the game",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Find::default()),
};
const ACTIONS: &[Action] = &[
    Action::new("find.text", "Find in all files", "Ctrl+Shift+F", |cx| cx.ed.find_in("find", ""))
        .icon(icons::LIST_MAGNIFYING_GLASS)
        .menu("Edit"),
    Action::new("find.name", "Find where its name is used", "", |cx| {
        if let Some(n) = name(cx) {
            cx.ed.find_in("find", &format!("\"{n}\""));
        }
    })
    .icon(icons::FILE_MAGNIFYING_GLASS)
    .menu("Edit")
    .when(|cx| name(cx).is_some()),
];
fn name(cx: &Cx) -> Option<String> {
    let i = cx.ed.docs.p.info(cx.ed.select.primary()?.thing)?;
    Some(i.name).filter(|n| !n.is_empty())
}

/// So lange bleibt die Frage unverändert, bevor gesucht wird
const REST: Duration = Duration::from_millis(200);
const HIGH: f32 = 20.0;

#[derive(Default)]
struct Find {
    q: Query,
    /// Frage und Stand der Texte: zuletzt gesehen, und seit wann
    seen: Option<(Query, u64, Instant)>,
    /// Dazu gehört, was dasteht oder gerade gesucht wird
    of: Option<(Query, u64)>,
    job: Option<JoinHandle<Found>>,
    found: Found,
    /// Zugeklappte Dateien
    shut: HashSet<String>,
    /// Sobald diese Szene offen ist: Datei und Zeile
    then: Option<(String, String, u32)>,
    focus: bool,
}
/// Eine Zeile der Liste
enum Row {
    /// Datei: ihr erster Treffer und wie viele es sind
    File(usize, usize),
    Hit(usize),
}

impl Panel for Find {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(t) = cx.ed.sought("find") {
            self.focus = true;
            if !t.is_empty() {
                self.q.text = t;
            }
        }
        if let Some((_, file, line)) = self.then.take_if(|t| t.0 == cx.ed.docs.scene) {
            pick(cx, &file, line);
        }
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 4 }).show(ui, |ui| self.head(ui));
        self.look(ui, cx);
        if self.found.hits.is_empty() {
            let (title, more) = if self.q.text.trim().len() < 2 {
                ("Find in all files", "At least two letters. In quotes, only what has exactly this name: \"altar\"")
            } else if self.job.is_some() {
                ("Searching", "")
            } else {
                ("Nothing found", "Models, pictures and sounds are not searched, the window Files does that")
            };
            return widgets::empty(ui, icons::LIST_MAGNIFYING_GLASS, title, more);
        }
        let rows = self.rows();
        let mut act = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().auto_shrink(false).show_rows(ui, HIGH, rows.len(), |ui, range| {
            for k in range {
                match rows[k] {
                    Row::File(first, n) => self.file(ui, first, n),
                    Row::Hit(h) => act = row(ui, &self.found.hits[h], k % 2 == 1).map(|a| (a, h)).or(act.take()),
                }
            }
        });
        if let Some((a, h)) = act {
            let h = &self.found.hits[h];
            match a {
                Click::Go => self.then = go(cx, h),
                Click::Text => cx.ed.open_file(&format!("{}:{}", h.file, h.line)),
            }
        }
    }
}
impl Find {
    fn head(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.scope(|ui| {
                ui.set_width((ui.available_width() - 260.0).clamp(80.0, 460.0));
                let r = widgets::field(ui, &mut self.q.text, "Text in all files");
                if std::mem::take(&mut self.focus) {
                    r.request_focus();
                }
            });
            let case = ui.toggle_value(&mut self.q.case, RichText::new(icons::TEXT_AA).size(14.0));
            case.named(egui::Role::Button, "Match case");
            case.on_hover_text("Match case");
            ui.toggle_value(&mut self.q.word, RichText::new("Word").size(12.0)).on_hover_text("Whole words only");
            if widgets::mini(ui, icons::ARROW_CLOCKWISE, "Search again").clicked() {
                self.of = None;
            }
            let n = self.found.hits.len();
            if n > 0 {
                let t = format!("{}{n} lines", if self.found.more { "the first " } else { "" });
                ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
            }
        });
    }
    /// Suchen, sobald sich Frage oder Text geändert haben und dann Ruhe ist
    fn look(&mut self, ui: &Ui, cx: &Cx) {
        if let Some(j) = self.job.take_if(|j| j.is_finished()) {
            self.found = j.join().unwrap_or_default();
        }
        let r = cx.ed.docs.stamp();
        if self.seen.as_ref().is_none_or(|s| s.0 != self.q || s.1 != r) {
            self.seen = Some((self.q.clone(), r, Instant::now()));
        }
        if self.of.as_ref().is_some_and(|o| o.0 == self.q && o.1 == r) || self.job.is_some() {
            return;
        }
        if self.q.text.trim().len() < 2 {
            self.found = Found::default();
            self.of = Some((self.q.clone(), r));
            return;
        }
        if self.seen.as_ref().is_some_and(|s| s.2.elapsed() < REST) {
            return ui.ctx().request_repaint_after(REST);
        }
        self.of = Some((self.q.clone(), r));
        let p = &cx.ed.docs.p;
        let open: HashMap<String, String> =
            p.unsaved_files().into_iter().filter_map(|f| Some((f.clone(), p.text(&f)?))).collect();
        let (dir, q, ctx) = (cx.ed.root.game(&cx.ed.game), self.q.clone(), ui.ctx().clone());
        self.job = Some(std::thread::spawn(move || {
            let f = scan(&dir, &open, &q);
            ctx.request_repaint();
            f
        }));
    }
    fn rows(&self) -> Vec<Row> {
        let mut out = vec![];
        let all = &self.found.hits;
        let mut k = 0;
        while k < all.len() {
            let n = all[k..].iter().take_while(|h| h.file == all[k].file).count();
            out.push(Row::File(k, n));
            if !self.shut.contains(&all[k].file) {
                out.extend((k..k + n).map(Row::Hit));
            }
            k += n;
        }
        out
    }
    fn file(&mut self, ui: &mut Ui, first: usize, n: usize) {
        let file = &self.found.hits[first].file;
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
        let g = ui.painter();
        g.rect_filled(r, 0.0, if resp.hovered() { theme::HOVER } else { theme::RAISED });
        let shut = self.shut.contains(file);
        resp.named(egui::Role::DisclosureTriangle, file).unfolds(!shut).holds(&n.to_string());
        let text = |x: f32, t: &str, size: f32, c: Color32| {
            g.text(r.left_center() + vec2(x, 0.0), Align2::LEFT_CENTER, t, FontId::proportional(size), c)
        };
        text(8.0, if shut { icons::CARET_RIGHT } else { icons::CARET_DOWN }, 11.0, theme::WEAK);
        let end = text(24.0, file, 12.5, theme::BRIGHT).right() - r.left();
        text(end + 10.0, &n.to_string(), 11.0, theme::FAINT);
        if resp.clicked() {
            let file = file.clone();
            if !self.shut.remove(&file) {
                self.shut.insert(file);
            }
        }
    }
}
enum Click {
    Go,
    /// In den Texteditor
    Text,
}
fn row(ui: &mut Ui, h: &Hit, odd: bool) -> Option<Click> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    let g = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    resp.named(egui::Role::Row, &h.text).holds(&format!("line {}", h.line));
    let fill = match (resp.hovered(), odd) {
        (true, _) => theme::HOVER,
        (_, true) => theme::STRIPE,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, fill);
    let mono = FontId::monospace(11.5);
    let at = r.left_center() + vec2(62.0, 0.0);
    g.text(at, Align2::RIGHT_CENTER, h.line.to_string(), mono.clone(), theme::FAINT);
    let mut job = LayoutJob::default();
    let form = |color, background| TextFormat { font_id: mono.clone(), color, background, ..Default::default() };
    let (a, b) = h.at;
    job.append(&h.text[..a], 0.0, form(theme::TEXT, Color32::TRANSPARENT));
    job.append(&h.text[a..b], 0.0, form(theme::BRIGHT, theme::ACCENT_DIM));
    job.append(&h.text[b..], 0.0, form(theme::TEXT, Color32::TRANSPARENT));
    job.wrap = egui::text::TextWrapping::no_max_width();
    let t = ui.fonts_mut(|f| f.layout_job(job));
    g.galley(egui::pos2(r.left() + 74.0, r.center().y - t.size().y / 2.0), t, theme::TEXT);
    let mut out = resp.clicked().then_some(Click::Go);
    resp.context_menu(|ui| {
        if ui.button("Open in the text editor").clicked() {
            out = Some(Click::Text);
            ui.close();
        }
        if ui.button("Copy the place").clicked() {
            ui.ctx().copy_text(format!("{}:{}", h.file, h.line));
            ui.close();
        }
    });
    out
}
/// Dorthin, wo sich diese Zeile bearbeiten lässt. Rückgabe: was noch zu tun ist, wenn die Szene offen ist
fn go(cx: &mut Cx, h: &Hit) -> Option<(String, String, u32)> {
    if let Some(s) = scene(&h.file) {
        if s == cx.ed.docs.scene {
            pick(cx, &h.file, h.line);
            return None;
        }
        cx.ed.ask(Ask::Scene(s.into()));
        return Some((s.into(), h.file.clone(), h.line));
    }
    crate::code::go(cx, &format!("{}:{}", h.file, h.line));
    None
}
/// `scenes/harbour/boats.toml` gehört zu `harbour`
pub(crate) fn scene(file: &str) -> Option<&str> {
    let f = file.strip_prefix("scenes/")?;
    f.split_once('/').map(|x| x.0).or_else(|| f.strip_suffix(".toml"))
}
/// Das Ding auswählen, in dessen Text diese Zeile steht, bei vielen in Zeilen genau das eine
pub(crate) fn pick(cx: &mut Cx, file: &str, line: u32) {
    let p = &cx.ed.docs.p;
    let Some(i) = p.list(file).into_iter().rfind(|i| i.line <= line) else { return };
    let row = p.rows(i.id).into_iter().map(|r| Item::row(i.id, r)).find(|r| p.line(*r) == Some(line));
    crate::inside::make_way(cx, i.id);
    cx.ed.select.only(row.unwrap_or(i.id.into()));
    cx.ed.show.push("inspector".into());
    if matches!(i.kind, Kind::Thing(_)) {
        cx.ed.run("view.focus");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_belong_to_scenes() {
        assert_eq!(scene("scenes/harbour.toml"), Some("harbour"));
        assert_eq!(scene("scenes/harbour/boats.toml"), Some("harbour"));
        assert_eq!(scene("scripts/harbour.luau"), None);
    }
}
