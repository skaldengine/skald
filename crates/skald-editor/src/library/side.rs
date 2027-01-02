use super::{
    Files,
    cards::{Card, Spot, last},
    carry, menu,
};
use crate::{
    asset::AssetKind,
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Align2, Color32, FontId, Frame, Margin, Response, Role, ScrollArea, Sense, Ui, pos2, vec2};

const HIGH: f32 = 25.0;
const KINDS: &str = "Kinds";
const SAVED: &str = "Saved searches";
const FOLDERS: &str = "Folders";
const PACKS: &str = "Packages";
pub const TOP: &str = "Folder of the game";

enum Line {
    Head(&'static str),
    Kind(Option<AssetKind>, usize),
    Saved(usize),
    Folder { path: String, depth: usize, open: Option<bool> },
    Pack(String),
}
struct Look<'a> {
    icon: &'a str,
    text: &'a str,
    count: String,
    depth: usize,
    on: bool,
    open: Option<bool>,
}

impl Files {
    pub(super) fn side(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let lines = self.lines(cx);
        Frame::new().inner_margin(Margin::same(6)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ScrollArea::vertical().auto_shrink(false).id_salt("side of the files").show_rows(
                ui,
                HIGH,
                lines.len(),
                |ui, range| lines[range].iter().for_each(|l| self.line(ui, cx, l)),
            );
        });
    }
    fn lines(&self, cx: &Cx) -> Vec<Line> {
        let mut all = vec![Line::Head(KINDS)];
        let shut = |t: &str| self.shut.contains(t);
        if !shut(KINDS) {
            let count = |k: AssetKind| cx.ed.library.all.get(&k).map_or(0, |m| m.len());
            all.push(Line::Kind(None, AssetKind::ALL.map(count).iter().sum()));
            all.extend(AssetKind::ALL.map(|k| Line::Kind(Some(k), count(k))));
        }
        if !self.saved.is_empty() {
            all.push(Line::Head(SAVED));
            all.extend((0..self.saved.len()).filter(|_| !shut(SAVED)).map(Line::Saved));
        }
        all.push(Line::Head(FOLDERS));
        if !shut(FOLDERS) {
            self.folders(cx, "", 0, &mut all);
        }
        let packs = &cx.ed.library.packs;
        if !packs.is_empty() {
            all.push(Line::Head(PACKS));
            all.extend(packs.iter().filter(|_| !shut(PACKS)).map(|p| Line::Pack(p.name.clone())));
        }
        all
    }
    fn folders(&self, cx: &Cx, path: &str, depth: usize, all: &mut Vec<Line>) {
        let own = cx.ed.library.desk.index.folder(path).map(|f| f.folders.as_slice()).unwrap_or_default();
        let open = (!own.is_empty()).then(|| self.open.contains(path));
        all.push(Line::Folder { path: path.into(), depth, open });
        if open == Some(true) {
            own.iter().for_each(|f| self.folders(cx, f, depth + 1, all));
        }
    }
    fn go(&mut self, cx: &mut Cx, spot: Spot) {
        self.spot = spot;
        self.search.clear();
        cx.ed.data.file.clear();
        cx.ed.library.desk.picked.clear();
    }
    fn line(&mut self, ui: &mut Ui, cx: &mut Cx, line: &Line) {
        let tiles = cx.ed.data.file.is_empty();
        match line {
            Line::Head(title) => {
                let open = !self.shut.contains(*title);
                if head(ui, title, open) {
                    if open {
                        self.shut.insert(title.to_string())
                    } else {
                        self.shut.remove(*title)
                    };
                }
            }
            Line::Kind(kind, count) => {
                let spot = kind.map_or(Spot::All, Spot::Kind);
                let look = Look {
                    icon: kind.map_or(icons::SQUARES_FOUR, AssetKind::icon),
                    text: kind.map_or("Everything", AssetKind::title),
                    count: count.to_string(),
                    depth: 0,
                    on: tiles && self.spot == spot,
                    open: None,
                };
                if row(ui, &look).clicked() {
                    let search = std::mem::take(&mut self.search);
                    self.go(cx, spot);
                    self.search = search;
                }
            }
            Line::Saved(nr) => {
                let Some(text) = self.saved.get(*nr).cloned() else { return };
                let on = tiles && self.spot == Spot::All && self.search == text;
                let look = Look { icon: icons::STAR, text: &text, count: String::new(), depth: 0, on, open: None };
                let r = row(ui, &look);
                if r.clicked() {
                    self.go(cx, Spot::All);
                    self.search = text;
                }
                r.context_menu(|ui| {
                    if ui.button(format!("{}   Forget this search", icons::TRASH)).clicked() {
                        self.saved.remove(*nr);
                        ui.close();
                    }
                });
            }
            Line::Pack(name) => {
                let on = tiles && self.spot == Spot::Pack(name.clone());
                let look = Look { icon: icons::PACKAGE, text: name, count: String::new(), depth: 0, on, open: None };
                if row(ui, &look).clicked() {
                    self.go(cx, Spot::Pack(name.clone()));
                }
            }
            Line::Folder { path, depth, open } => self.folder(ui, cx, path, *depth, *open),
        }
    }
    fn folder(&mut self, ui: &mut Ui, cx: &mut Cx, path: &str, depth: usize, open: Option<bool>) {
        let on = cx.ed.data.file.is_empty() && self.spot == Spot::Folder(path.into());
        let text = if path.is_empty() { TOP } else { last(path) };
        let icon = if open == Some(true) { icons::FOLDER_OPEN } else { icons::FOLDER };
        let r = row(ui, &Look { icon, text, count: String::new(), depth, on, open });
        let caret = r.rect.left() + 16.0 + depth as f32 * 12.0;
        let at_caret = r.interact_pointer_pos().is_some_and(|p| p.x < caret);
        if open.is_some() && (r.clicked() && at_caret || r.double_clicked() && !at_caret) {
            if !self.open.remove(path) {
                self.open.insert(path.into());
            }
        } else if r.clicked() {
            self.go(cx, Spot::Folder(path.into()));
        }
        if !path.is_empty() {
            let card = Card::folder(path);
            if r.secondary_clicked() {
                cx.ed.library.desk.picked = vec![card.clone()];
            }
            r.context_menu(|ui| menu::ui(ui, cx, &card));
        }
        carry::target(ui, cx, r.rect, path);
    }
}
fn head(ui: &mut Ui, title: &str, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    resp.named(Role::DisclosureTriangle, title).unfolds(open);
    let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
    let ink = if resp.hovered() { theme::text() } else { theme::faint() };
    let (g, left) = (ui.painter(), Align2::LEFT_CENTER);
    g.text(r.left_center() + vec2(3.0, 0.0), left, caret, FontId::proportional(9.0), ink);
    g.text(r.left_center() + vec2(16.0, 0.0), left, title, FontId::proportional(11.5), ink);
    resp.clicked()
}
fn row(ui: &mut Ui, look: &Look) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    resp.named(Role::Row, look.text).on(look.on);
    if !look.count.is_empty() {
        resp.holds(&look.count);
    }
    if look.depth > 0 {
        resp.level(look.depth);
    }
    if let Some(open) = look.open {
        resp.unfolds(open);
    }
    let fill = match (look.on, resp.hovered()) {
        (true, _) => theme::select(),
        (_, true) => theme::hover(),
        _ => Color32::TRANSPARENT,
    };
    let g = ui.painter();
    g.rect_filled(r, theme::ROUND, fill);
    let left = Align2::LEFT_CENTER;
    let mut x = r.left() + 7.0 + look.depth as f32 * 12.0;
    if let Some(open) = look.open {
        let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
        g.text(pos2(x - 5.0, r.center().y), left, caret, FontId::proportional(9.0), theme::weak());
    }
    x += if look.count.is_empty() { 8.0 } else { 0.0 };
    let ink = if look.on { theme::accent() } else { theme::weak() };
    g.text(pos2(x, r.center().y), left, look.icon, FontId::proportional(14.0), ink);
    let ink = if look.on { theme::on_select() } else { theme::text() };
    let room = r.right() - x - 21.0 - if look.count.is_empty() { 4.0 } else { 34.0 };
    let t = widgets::cut(ui, look.text, 12.5, ink, room);
    g.galley(pos2(x + 21.0, r.center().y - t.size().y / 2.0), t, ink);
    let right = r.right_center() - vec2(6.0, 0.0);
    g.text(right, Align2::RIGHT_CENTER, &look.count, FontId::proportional(10.5), theme::faint());
    resp
}
