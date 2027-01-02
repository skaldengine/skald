use super::{Words, kinds::given, lore::Word};
use crate::{
    named::Named,
    theme::{self, widgets},
};
use egui::{
    Area, Color32, FontId, Frame, Galley, Id, Margin, Order, Rect, Role, ScrollArea, Sense, Stroke, TextFormat, Ui,
    text::LayoutJob, vec2,
};
use std::sync::Arc;

const WIDE: f32 = 460.0;
const ROW: f32 = 20.0;
const ROWS: usize = 8;
const EDGE: f32 = 6.0;

impl Words {
    pub(super) fn show(&mut self, ui: &Ui, id: Id, caret: Rect) -> Option<usize> {
        let screen = ui.ctx().content_rect();
        let wide = WIDE.min(screen.width() - 4.0 * EDGE);
        let (word, nth) = match (&self.list, &self.call) {
            (Some(l), _) => (&l.found.all[l.at], None),
            (None, Some((word, nth))) => (word, Some(*nth)),
            _ => {
                self.place = None;
                return None;
            }
        };
        let told = told(ui, word, nth, wide);
        let rows = self.list.as_ref().map_or(0, |l| l.found.all.len().min(ROWS)) as f32 * ROW;
        let gap = if rows > 0.0 && told.is_some() { EDGE } else { 0.0 };
        let high = rows + gap + told.as_ref().map_or(0.0, |t| t.size().y) + 2.0 * EDGE;
        let below = caret.bottom() + 3.0;
        let y = if below + high > screen.bottom() { (caret.top() - 3.0 - high).max(screen.top()) } else { below };
        let x = caret.left().min(screen.right() - wide - 2.0 * EDGE).max(screen.left());
        let title = if rows > 0.0 { "Words" } else { "Call" };
        let area = Area::new(id.with("words")).order(Order::Foreground).fixed_pos(egui::pos2(x, y));
        let made = area.fade_in(false).show(ui.ctx(), |ui| {
            Named::named(&*ui, Role::ListBox, title);
            let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
            f.inner_margin(Margin::same(EDGE as i8)).show(ui, |ui| {
                ui.set_width(wide);
                ui.spacing_mut().item_spacing.y = 0.0;
                let hit = if rows > 0.0 { self.rows(ui, rows) } else { None };
                if let Some(t) = told {
                    ui.add_space(gap);
                    let (r, resp) = ui.allocate_exact_size(vec2(wide, t.size().y), Sense::hover());
                    resp.says(t.text());
                    ui.painter().galley(r.min, t, theme::text());
                }
                hit
            })
        });
        self.place = Some(made.response.rect);
        made.inner.inner
    }
    fn rows(&mut self, ui: &mut Ui, high: f32) -> Option<usize> {
        let list = self.list.as_mut()?;
        let jumps = std::mem::take(&mut list.jumps);
        let mut hit = None;
        let area = ScrollArea::vertical().id_salt("words").auto_shrink(false);
        area.min_scrolled_height(high).max_height(high).show(ui, |ui| {
            for (n, word) in list.found.all.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
                let on = n == list.at;
                if on && jumps {
                    ui.scroll_to_rect(r, None);
                }
                if !ui.is_rect_visible(r) {
                    continue;
                }
                resp.named(Role::Row, &word.name).on(on);
                if on || resp.hovered() {
                    ui.painter().rect_filled(r, theme::ROUND, if on { theme::select() } else { theme::hover() });
                }
                let color = if word.is_call { theme::link() } else { theme::bright() };
                let font = FontId::monospace(12.5);
                let name = ui.painter().layout_no_wrap(word.name.clone(), font, color);
                let left = r.left() + 6.0;
                let room = r.right() - left - name.size().x - 14.0;
                let kind = widgets::cut(ui, &word.kind, 11.5, theme::weak(), room);
                let to = left + name.size().x + 8.0;
                ui.painter().galley(egui::pos2(left, r.center().y - name.size().y / 2.0), name, color);
                ui.painter().galley(egui::pos2(to, r.center().y - kind.size().y / 2.0), kind, theme::weak());
                if resp.clicked() {
                    hit = Some(n);
                }
            }
        });
        hit
    }
}
fn told(ui: &Ui, word: &Word, nth: Option<usize>, wide: f32) -> Option<Arc<Galley>> {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wide;
    let mut put = |t: &str, font, color: Color32| job.append(t, 0.0, TextFormat::simple(font, color));
    let code = || FontId::monospace(12.0);
    if word.is_call && !word.kind.is_empty() {
        put(&word.name, code(), theme::link());
        let now = nth.and_then(|n| given(&word.kind).get(n).copied());
        match now.and_then(|now| Some((now, word.kind.find(now)?))) {
            Some((now, at)) => {
                put(&word.kind[..at], code(), theme::weak());
                put(now, code(), theme::bright());
                put(&word.kind[at + now.len()..], code(), theme::weak());
            }
            None => put(&word.kind, code(), theme::weak()),
        }
    }
    if !word.help.is_empty() {
        let line = if word.is_call && !word.kind.is_empty() { "\n" } else { "" };
        put(&format!("{line}{}", word.help), FontId::proportional(12.0), theme::text());
    }
    (!job.is_empty()).then(|| ui.painter().layout_job(job))
}
