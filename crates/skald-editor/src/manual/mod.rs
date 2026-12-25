//! Die Anleitung im Editor: alle Seiten, Suche darin, Verweise führen weiter. F1 zeigt, was zur Auswahl gehört.
pub mod page;
pub mod parse;

use crate::named::Named;
use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{RichText, ScrollArea, Sense, Ui, vec2};
use page::Page;
use parse::{Part, anchor, parse};
use serde_json::{Value, json};
use skald_packages::{Packages, docs::Page as Brought};
use std::{path::Path, sync::Arc};

pub const PANEL: PanelInfo = PanelInfo {
    id: "manual",
    title: "Manual",
    icon: icons::BOOK_OPEN_TEXT,
    help: "The whole documentation, searchable",
    home: Home::Hidden,
    actions: &[Action::new("manual.about", "Explain the selection", "F1", |cx| {
        let info = cx.ed.select.primary().and_then(|i| cx.ed.docs.p.info(i.thing));
        cx.ed.explain(&info.map_or("editor".into(), |i| format!("scene-format#{}", i.key)));
    })
    .icon(icons::QUESTION)
    .menu("Help")],
    make: || Box::new(Manual::default()),
};
/// Womit man anfängt, der Rest folgt dem Alphabet
const FIRST: &[&str] = &["getting-started", "editor", "scene-format", "scripting", "materials", "lights", "animation"];

struct Entry {
    file: String,
    title: String,
    text: String,
}
struct Hit {
    file: usize,
    head: String,
    line: String,
}
#[derive(Default)]
struct Manual {
    all: Vec<Entry>,
    open: String,
    page: Page,
    back: Vec<String>,
    search: String,
    hits: Vec<Hit>,
    packs: Option<Packages>,
}
impl Panel for Manual {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!({ "page": self.open })
    }
    fn restore(&mut self, v: &Value) {
        self.open = v["page"].as_str().unwrap_or_default().into();
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let packs = cx.live.as_ref().map(|l| &l.a.packs).filter(|p| self.packs.as_ref().is_none_or(|o| !same(o, p)));
        if packs.is_some() || self.all.is_empty() {
            self.packs = packs.cloned().or(self.packs.take());
            let brought = self.packs.as_ref().map(Packages::pages).unwrap_or_default();
            self.all = read(&cx.ed.root.engine("docs/en"), brought);
            self.hits = find(&self.all, &self.search);
            if self.all.is_empty() {
                return widgets::empty(ui, icons::BOOK, "The manual is missing", "It belongs into docs/en");
            }
            let first = if self.open.is_empty() { FIRST[0].into() } else { self.open.clone() };
            self.go(&first, false);
        }
        if let Some(to) = cx.ed.manual.take() {
            self.go(&to, true);
        }
        egui::Panel::left("manual pages").default_size(212.0).size_range(150.0..=360.0).show(ui, |ui| self.list(ui));
        if let Some(link) = self.page.ui(ui) {
            self.follow(ui, cx, &link);
        }
    }
}
impl Manual {
    /// `page#heading`
    fn go(&mut self, to: &str, keep: bool) {
        let (file, head) = to.split_once('#').unwrap_or((to, ""));
        let below = format!("/{file}");
        let exact = self.all.iter().find(|e| e.file == file);
        let Some(e) = exact.or_else(|| self.all.iter().find(|e| e.file.ends_with(&below))) else {
            return log::warn!("The manual has no page '{file}'");
        };
        let file = e.file.as_str();
        if keep && self.open != file {
            self.back.push(std::mem::take(&mut self.open));
        }
        if self.open != file || self.page.parts.is_empty() {
            (self.open, self.page) = (file.into(), Page::new(parse(&e.text)));
        }
        if !head.is_empty() {
            self.page.goal = goal(&self.page.parts, head);
        }
    }
    fn follow(&mut self, ui: &Ui, cx: &mut Cx, link: &str) {
        if link.starts_with("http") {
            ui.ctx().open_url(egui::OpenUrl::new_tab(link));
        } else if let Some(h) = link.strip_prefix('#') {
            self.page.goal = Some(h.into());
        } else if link.contains(".md") {
            let file = link.rsplit('/').next().unwrap_or(link);
            self.go(&file.replace(".md", ""), true);
        } else {
            // Ein Verweis auf eine Quelldatei
            cx.ed.open_file(link.trim_start_matches("../"));
        }
    }
    fn list(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        let mut go = None;
        ui.horizontal(|ui| {
            let on = !self.back.is_empty();
            if widgets::tool(ui, on, false, theme::icon(icons::ARROW_LEFT), "Back", 26.0).clicked() {
                go = self.back.pop().map(|p| (p, false));
            }
            if widgets::search(ui, &mut self.search, "Search the manual") {
                self.hits = find(&self.all, &self.search);
            }
        });
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if self.search.trim().len() < 2 {
                for e in &self.all {
                    if line(ui, &e.title, "", e.file == self.open) {
                        go = Some((e.file.clone(), true));
                    }
                }
                return;
            }
            if self.hits.is_empty() {
                ui.label(RichText::new("Nothing found").color(theme::WEAK));
            }
            for h in &self.hits {
                let e = &self.all[h.file];
                let title = if h.head.is_empty() { e.title.clone() } else { format!("{} › {}", e.title, h.head) };
                if line(ui, &title, &h.line, false) {
                    go = Some((format!("{}#{}", e.file, anchor(&h.head)), true));
                }
            }
        });
        if let Some((to, keep)) = go {
            self.go(&to, keep);
        }
    }
}
/// Eine Überschrift, die mit dem Gesuchten beginnt, zählt auch: `entity` findet `[[entity]]: a thing`
fn goal(parts: &[Part], head: &str) -> Option<String> {
    let all = parts.iter().filter_map(|p| if let Part::Head(_, t) = p { Some(anchor(t)) } else { None });
    let all: Vec<String> = all.collect();
    let full = all.iter().find(|a| *a == head);
    full.or_else(|| all.iter().find(|a| a.split('-').next() == Some(head))).cloned()
}
fn line(ui: &mut Ui, title: &str, more: &str, on: bool) -> bool {
    let high = if more.is_empty() { theme::ROW } else { 38.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::click());
    resp.named(egui::Role::Row, title).on(on);
    if on || resp.hovered() {
        ui.painter().rect_filled(r, 4.0, if on { theme::SELECT } else { theme::HOVER });
    }
    let t = widgets::cut(ui, title, 12.5, if on { theme::BRIGHT } else { theme::TEXT }, r.width() - 14.0);
    let y = if more.is_empty() { r.center().y - t.size().y / 2.0 } else { r.top() + 4.0 };
    ui.painter().galley(egui::pos2(r.left() + 8.0, y), t, theme::TEXT);
    if !more.is_empty() {
        let m = widgets::cut(ui, more, 11.0, theme::FAINT, r.width() - 14.0);
        ui.painter().galley(egui::pos2(r.left() + 8.0, r.top() + 20.0), m, theme::FAINT);
    }
    resp.clicked()
}
fn same(a: &Packages, b: &Packages) -> bool {
    a.game == b.game && Arc::ptr_eq(&a.list, &b.list)
}
fn read(dir: &Path, brought: Vec<Brought>) -> Vec<Entry> {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path());
    let one = |p: std::path::PathBuf| {
        let file = p.file_stem()?.to_str()?.to_string();
        let text = std::fs::read_to_string(p.with_extension("md")).ok()?;
        let title = text.lines().next()?.trim_start_matches(['#', ' ']).to_string();
        Some(Entry { file, title, text })
    };
    let mut v: Vec<Entry> = files.filter(|p| p.extension().is_some_and(|e| e == "md")).filter_map(one).collect();
    let at = |e: &Entry| FIRST.iter().position(|f| *f == e.file).unwrap_or(FIRST.len());
    v.sort_by(|a, b| at(a).cmp(&at(b)).then(a.title.cmp(&b.title)));
    let brought = brought.into_iter().map(|p| {
        let title = p.from.as_ref().map_or_else(|| p.title().into(), |from| format!("{} ({from})", p.title()));
        Entry { file: p.address(), title, text: p.text }
    });
    brought.chain(v).collect()
}
/// Jedes Wort muss in der Zeile stehen. Überschriften und kurze Zeilen zuerst
fn find(all: &[Entry], q: &str) -> Vec<Hit> {
    let words: Vec<String> = q.to_lowercase().split_whitespace().map(String::from).collect();
    // Das Suchfeld wurde gerade geleert
    let Some(first) = words.first() else { return vec![] };
    let mut out: Vec<(i32, Hit)> = vec![];
    for (file, e) in all.iter().enumerate() {
        let mut head = String::new();
        for l in e.text.lines() {
            let is_head = l.starts_with('#');
            if is_head {
                head = l.trim_start_matches(['#', ' ']).replace('`', "");
            }
            let low = l.to_lowercase();
            if words.iter().all(|w| low.contains(w)) {
                // `| \`fog\` | …`: der Eintrag selbst geht vor jeder Erwähnung
                let own = low.trim_start_matches(['|', ' ', '`']).starts_with(first.as_str());
                let score = is_head as i32 * 60 + own as i32 * 40 - (l.len() as i32 / 60).min(20);
                let line: String = parse::bits(l.trim_matches(['|', ' ', '#'])).into_iter().map(|b| b.text).collect();
                out.push((score, Hit { file, head: head.clone(), line: if is_head { String::new() } else { line } }));
            }
        }
    }
    out.sort_by_key(|h| -h.0);
    out.truncate(120);
    out.into_iter().map(|h| h.1).collect()
}
impl crate::Editor {
    /// Anleitung an dieser Stelle öffnen: `scene-format#light`
    pub fn explain(&mut self, at: &str) {
        self.manual = Some(at.into());
        self.show.push("manual".into());
    }
}
/// Alle Überschriften für die Suche: Seite, ihr Titel, Überschrift
pub fn headings(dir: &Path, brought: Vec<Brought>) -> Vec<(String, String, String)> {
    let mut out = vec![];
    for e in read(dir, brought) {
        let mut code = false;
        for l in e.text.lines() {
            code ^= l.starts_with("```");
            if let Some(h) = l.strip_prefix('#').filter(|_| !code) {
                let h = h.trim_start_matches(['#', ' ']).replace('`', "");
                out.push((e.file.clone(), e.title.clone(), h));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_emptied_search_finds_nothing() {
        let page = Entry { file: "sky".into(), title: "Sky".into(), text: "# Sky\n\n| `fog` | thick |\n".into() };
        let all = [page];
        assert!(find(&all, "").is_empty() && find(&all, "  ").is_empty());
        let hits = find(&all, "FOG");
        assert_eq!((hits.len(), hits[0].head.as_str()), (1, "Sky"));
    }
    #[test]
    fn a_page_of_a_package_is_found_by_its_name() {
        let page = Brought { from: Some("lamps".into()), name: "care".into(), text: "# Care\n\nOil them.".into() };
        let all = read(Path::new("no such folder"), vec![page]);
        assert_eq!((all[0].file.as_str(), all[0].title.as_str()), ("lamps/care", "Care (lamps)"));
        assert_eq!(find(&all, "oil").len(), 1);
        let mut manual = Manual { all, ..Default::default() };
        manual.go("care", false);
        assert_eq!(manual.open, "lamps/care");
    }
}
