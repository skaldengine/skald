//! Suche nach allem mit Strg+P: Befehle, Dinge der Szene, Bibliothek, Einstellungen, Dateien, Anleitung.
//! Enter führt aus, Tab wechselt den Bereich.
mod filter;
mod find;
mod line;

use crate::named::Named;
use crate::{
    editor::{Ask, Cx},
    theme::{self, icons},
};
use egui::{
    Align2, Context, Frame, Id, Key, Margin, Modifiers, ScrollArea, Sense, Stroke, TextEdit, Ui,
    text::{CCursor, CCursorRange},
    vec2,
};
pub use find::{Act, Hit, Kind};
use find::{Sources, find};

/// Offene Suche
#[derive(Default)]
pub struct Palette {
    query: String,
    /// Nur diese Art, `None`: alles
    only: Option<Kind>,
    hits: Vec<Hit>,
    of: Option<(String, Option<Kind>, u64)>,
    /// Zeile, auf der die Pfeiltasten stehen
    at: usize,
    /// Dorthin soll die Liste rollen
    jump: bool,
    jump_to_end: bool,
    sources: Option<Sources>,
}
impl Palette {
    /// Gleich bei den Szenen
    pub fn scenes() -> Self {
        Self { only: Some(Kind::Scene), ..Default::default() }
    }
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }
}

pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut p) = cx.ed.palette.take() else { return };
    // Darunter bleibt kein Menü offen
    egui::Popup::close_all(ctx);
    let mut open = !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let area = egui::Area::new(Id::unique("palette")).order(egui::Order::Foreground);
    let r = area.anchor(Align2::CENTER_TOP, vec2(0.0, 76.0)).show(ctx, |ui| {
        ui.named(egui::Role::Dialog, "Search everything");
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.set_width(680.0);
            p.keys(ui);
            p.head(ui, cx);
            p.refresh(cx);
            ui.add_space(2.0);
            p.kinds(ui);
            ui.separator();
            let enter = ui.input(|i| i.key_pressed(Key::Enter));
            match p.list(ui, enter).map(|k| &p.hits[k].act) {
                Some(Act::Nothing) | None => {}
                Some(Act::Write(text)) => (p.query, p.jump_to_end) = (text.clone(), true),
                Some(act) => {
                    run(cx, act);
                    open = false;
                }
            }
        });
    });
    let outside = ctx.input(|i| i.pointer.any_pressed())
        && ctx.pointer_interact_pos().is_some_and(|m| !r.response.rect.contains(m));
    if open && !outside {
        cx.ed.palette = Some(p);
    }
}
impl Palette {
    fn keys(&mut self, ui: &Ui) {
        let (down, up, next, back) = ui.input_mut(|i| {
            (
                i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown),
                i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp),
                i.count_and_consume_key(Modifiers::NONE, Key::Tab),
                i.count_and_consume_key(Modifiers::SHIFT, Key::Tab),
            )
        });
        let last = self.hits.len().saturating_sub(1);
        self.jump = down + up > 0;
        self.at = (self.at + down).min(last).saturating_sub(up);
        let n = Kind::ALL.len() + 1;
        let now = self.only.map_or(0, |k| 1 + Kind::ALL.iter().position(|x| *x == k).unwrap_or(0));
        let new = (now + next + back * (n - 1)) % n;
        if new != now {
            self.only = new.checked_sub(1).map(|k| Kind::ALL[k]);
        }
    }
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let id = Id::unique("palette query");
        if std::mem::take(&mut self.jump_to_end)
            && let Some(mut s) = TextEdit::load_state(ui.ctx(), id)
        {
            s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(self.query.chars().count()))));
            s.store(ui.ctx(), id);
        }
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(icons::MAGNIFYING_GLASS).size(17.0).color(theme::FAINT));
            let edit = TextEdit::singleline(&mut self.query)
                .id(id)
                .hint_text("Commands, objects, files, settings, manual, or has:light, tag:tree, is:changed …")
                .font(egui::FontId::proportional(16.0))
                .frame(Frame::NONE)
                .lock_focus(true)
                .margin(Margin::symmetric(4, 6))
                .desired_width(612.0);
            ui.add(edit).request_focus();
            star(ui, cx, self.query.trim());
        });
    }
    /// Gesucht wird nur, wenn sich Frage oder Vorrat geändert haben
    fn refresh(&mut self, cx: &mut Cx) {
        let stock = cx.ed.docs.stamp() ^ cx.ed.library.round << 40;
        let now = Some((self.query.clone(), self.only, stock));
        if self.of == now {
            return;
        }
        let s = self.sources.get_or_insert_with(|| Sources::read(&cx.ed.root, &cx.ed.game));
        self.hits = find(cx, s, &self.query, self.only);
        if self.of.as_ref().map(|o| (&o.0, o.1)) != Some((&self.query, self.only)) {
            self.at = 0;
        }
        self.at = self.at.min(self.hits.len().saturating_sub(1));
        self.of = now;
    }
    fn kinds(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.add_space(6.0);
            for k in std::iter::once(None).chain(Kind::ALL.map(Some)) {
                let on = self.only == k;
                let t = k.map_or("Everything", Kind::title);
                let ink = if on { theme::ON_ACCENT } else { theme::WEAK };
                let b = egui::Button::new(egui::RichText::new(t).size(11.5).color(ink)).stroke(Stroke::NONE);
                let b = b.fill(if on { theme::ACCENT } else { theme::RAISED }).min_size(vec2(0.0, 20.0));
                if ui.add(b).clicked() {
                    self.only = k;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Tab").size(11.0).color(theme::FAINT));
            });
        });
    }
    /// Rückgabe: ausgeführte Zeile
    fn list(&mut self, ui: &mut Ui, enter: bool) -> Option<usize> {
        let mut out = Some(self.at).filter(|_| enter && !self.hits.is_empty());
        if self.hits.is_empty() {
            ui.add_space(8.0);
            ui.vertical_centered(|ui| ui.weak("Nothing found"));
            ui.add_space(8.0);
        }
        // Auch in einem niedrigen Fenster endet die Liste vor dem Rand
        let high = (ui.ctx().content_rect().height() - 210.0).clamp(120.0, 460.0);
        ScrollArea::vertical().max_height(high).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut last = None;
            for (i, h) in self.hits.iter().enumerate() {
                if self.only.is_none() && last != Some(h.kind) && !self.query.trim().is_empty() {
                    ui.add_space(if last.is_some() { 6.0 } else { 0.0 });
                    let t = theme::strong(h.kind.title()).size(11.0).color(theme::FAINT);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.label(t);
                    });
                }
                last = Some(h.kind);
                if row(ui, h, i == self.at, self.jump) {
                    out = Some(i);
                }
            }
        });
        out
    }
}
fn star(ui: &mut Ui, cx: &mut Cx, query: &str) {
    let all = &mut cx.ed.prefs.searches;
    let at = all.iter().position(|s| s == query);
    let tip = if at.is_some() { "Forget this search" } else { "Save this search" };
    let icon = theme::icon(icons::STAR).color(if at.is_some() { theme::ACCENT } else { theme::FAINT });
    if theme::widgets::tool(ui, !query.is_empty(), false, icon, tip, 26.0).clicked() {
        match at {
            Some(k) => drop(all.remove(k)),
            None => all.push(query.into()),
        }
    }
}
fn row(ui: &mut Ui, h: &Hit, on: bool, jump: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
    resp.named(egui::Role::Row, &h.title).on(on).holds(&h.tail);
    if on || resp.hovered() {
        ui.painter().rect_filled(r, 5.0, if on { theme::SELECT } else { theme::HOVER });
    }
    if on && jump {
        resp.scroll_to_me(None);
    }
    let p = ui.painter();
    let font = egui::FontId::proportional(13.0);
    p.text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, h.icon, font.clone(), h.tint);
    let t = theme::widgets::cut(ui, &h.title, 13.0, theme::BRIGHT, r.width() * 0.62);
    let w = t.size().x;
    p.galley(r.left_center() + vec2(38.0, -t.size().y / 2.0), t, theme::BRIGHT);
    let small = egui::FontId::proportional(11.0);
    let end = p.text(r.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, &h.tail, small, theme::FAINT);
    let room = end.left() - r.left() - w - 62.0;
    if room > 30.0 {
        let more = theme::widgets::cut(ui, &h.more, 11.5, theme::WEAK, room);
        p.galley(r.left_center() + vec2(50.0 + w, -more.size().y / 2.0), more, theme::WEAK);
    }
    resp.clicked()
}
fn run(cx: &mut Cx, a: &Act) {
    let ed = &mut *cx.ed;
    match a {
        Act::Line(l) => line::run(cx, l),
        Act::Write(_) | Act::Nothing => {}
        Act::Run(id) => ed.run(id),
        Act::Show(id) => ed.show.push((*id).into()),
        Act::Scene(s) => ed.ask(Ask::Scene(s.clone())),
        Act::Thing(i) => {
            ed.select.only(*i);
            ed.show.push("inspector".into());
            ed.run("view.focus");
        }
        Act::Seek(panel, text) => ed.find_in(panel, text),
        Act::File(f) if ed.show_file(f) => {}
        Act::File(f) => ed.open_file(f),
        Act::Page(at) => ed.explain(at),
    }
}
