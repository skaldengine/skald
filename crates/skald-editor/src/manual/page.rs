//! Eine Seite der Anleitung zeichnen. Was nicht zu sehen ist, wird übersprungen: Manche Seiten haben tausend Zeilen.
use super::parse::{Bit, Part, Style, anchor};
use crate::named::Named;
use crate::theme::{self, icons, widgets};
use egui::{
    Align, Color32, CursorIcon, FontId, Frame, Margin, Rect, ScrollArea, Sense, Stroke, TextFormat, Ui, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

/// Breiter liest es sich nicht gut
const WIDE: f32 = 820.0;
const SIZE: f32 = 13.5;

#[derive(Default)]
pub struct Page {
    pub parts: Vec<Part>,
    /// Höhe jedes Teils bei dieser Breite, sobald er einmal zu sehen war
    high: Vec<f32>,
    width: f32,
    /// Dorthin soll die Seite springen
    pub goal: Option<String>,
}
impl Page {
    pub fn new(parts: Vec<Part>) -> Self {
        Self { high: vec![0.0; parts.len()], parts, ..Default::default() }
    }
    /// Rückgabe: angeklickter Verweis
    pub fn ui(&mut self, ui: &mut Ui) -> Option<String> {
        let mut hit = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let w = (ui.available_width() - 32.0).min(WIDE);
            if (w - self.width).abs() > 0.5 {
                (self.width, self.high) = (w, vec![0.0; self.parts.len()]);
            }
            let left = ui.max_rect().left() + ((ui.available_width() - w) / 2.0).max(16.0);
            ui.add_space(14.0);
            let to = self.goal.as_ref().and_then(|g| self.parts.iter().position(|p| is(p, g)));
            // Zum Springen müssen alle Höhen darüber bekannt sein
            let all = to.is_some() || self.high.contains(&0.0);
            for (i, p) in self.parts.iter().enumerate() {
                let top = ui.cursor().top();
                let r = Rect::from_min_size(pos2(left, top), vec2(w, self.high[i].max(1.0)));
                if !all && !ui.is_rect_visible(r) {
                    ui.advance_cursor_after_rect(r);
                    continue;
                }
                let b = egui::UiBuilder::new().max_rect(Rect::from_min_size(r.min, vec2(w, f32::INFINITY)));
                let o = ui.scope_builder(b.id_salt(i), |ui| {
                    ui.set_width(w);
                    part(ui, p, &mut hit);
                });
                self.high[i] = o.response.rect.height().max(1.0);
                if to == Some(i) {
                    ui.scroll_to_rect(o.response.rect, Some(Align::Min));
                }
            }
            self.goal = None;
            ui.add_space(60.0);
        });
        hit
    }
}
fn is(p: &Part, goal: &str) -> bool {
    matches!(p, Part::Head(_, t) if anchor(t) == goal || t.to_lowercase() == goal)
}
fn part(ui: &mut Ui, p: &Part, hit: &mut Option<String>) {
    let w = ui.available_width();
    match p {
        Part::Head(n, t) => {
            let size = [24.0, 18.0, 15.0, 13.5][(*n as usize - 1).min(3)];
            ui.add_space(if *n == 1 { 2.0 } else { 14.0 });
            ui.label(theme::strong(t).size(size).color(theme::BRIGHT));
            if *n < 3 {
                let y = ui.cursor().top();
                let x = ui.max_rect().x_range();
                ui.painter().hline(x, y, Stroke::new(1.0, theme::LINE));
            }
            ui.add_space(6.0);
        }
        Part::Text(b) => {
            text(ui, b, w, theme::TEXT, false, hit);
            ui.add_space(8.0);
        }
        Part::Point(depth, b) => {
            let x = 14.0 + *depth as f32 * 16.0;
            ui.horizontal_top(|ui| {
                ui.add_space(x);
                ui.painter().circle_filled(ui.cursor().min + vec2(-8.0, 9.0), 2.0, theme::ACCENT);
                text(ui, b, w - x - 8.0, theme::TEXT, false, hit);
            });
            ui.add_space(2.0);
        }
        Part::Code(_, t) => {
            let f = Frame::new().fill(theme::WELL).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(6);
            let r = f.inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
                ui.set_width(w - 26.0);
                let job = |ui: &Ui| ui.fonts_mut(|f| f.layout_job(code(t, w - 60.0)));
                let g = job(ui);
                let (r, resp) = ui.allocate_exact_size(g.size(), Sense::hover());
                resp.says(g.text());
                ui.painter().galley(r.min, g, theme::TEXT);
            });
            let at = Rect::from_min_size(r.response.rect.right_top() + vec2(-32.0, 5.0), vec2(26.0, 26.0));
            let copy = ui.put(at, |ui: &mut Ui| widgets::mini(ui, icons::COPY, "Copy"));
            if copy.clicked() {
                ui.ctx().copy_text(t.clone());
            }
            ui.add_space(10.0);
        }
        Part::Table(rows) => {
            table(ui, rows, w, hit);
            ui.add_space(12.0);
        }
    }
}
fn table(ui: &mut Ui, rows: &[Vec<Vec<Bit>>], w: f32, hit: &mut Option<String>) {
    let cols = widths(rows, w);
    ui.spacing_mut().item_spacing.y = 0.0;
    for (n, row) in rows.iter().enumerate() {
        if n == 0 && row.iter().all(|c| c.is_empty()) {
            continue;
        }
        let bg = ui.painter().add(egui::Shape::Noop);
        let r = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (c, w) in row.iter().zip(&cols) {
                ui.vertical(|ui| {
                    ui.set_width(*w);
                    ui.add_space(5.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(8.0);
                        text(ui, c, w - 16.0, if n == 0 { theme::WEAK } else { theme::TEXT }, n == 0, hit);
                    });
                    ui.add_space(5.0);
                });
            }
        });
        let r = Rect::from_min_size(r.response.rect.min, vec2(w, r.response.rect.height()));
        let fill = if n == 0 { theme::RAISED } else { Color32::TRANSPARENT };
        ui.painter().set(bg, egui::Shape::rect_filled(r, 0.0, fill));
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, theme::LINE));
    }
}
/// Schmale Spalten so breit wie ihr Text, die anderen teilen sich den Rest
fn widths(rows: &[Vec<Vec<Bit>>], w: f32) -> Vec<f32> {
    let n = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let long = |k: usize| {
        let chars =
            rows.iter().filter_map(|r| r.get(k)).map(|c| c.iter().map(|b| b.text.chars().count()).sum::<usize>());
        chars.max().unwrap_or(0) as f32 * 7.4 + 24.0
    };
    let want: Vec<f32> = (0..n).map(|k| long(k).max(50.0)).collect();
    let small = |v: f32| v <= w / n as f32;
    let used: f32 = want.iter().filter(|v| small(**v)).sum();
    let big: f32 = want.iter().filter(|v| !small(**v)).map(|v| v.sqrt()).sum();
    let mut out: Vec<f32> = want.iter().map(|v| if small(*v) { *v } else { v.sqrt() / big * (w - used) }).collect();
    let left = w - out.iter().sum::<f32>();
    if let Some(l) = out.last_mut() {
        *l += left.max(0.0);
    }
    out
}
/// Fließtext mit anklickbaren Verweisen
fn text(ui: &mut Ui, bits: &[Bit], w: f32, ink: Color32, head: bool, hit: &mut Option<String>) {
    let mut job = LayoutJob { wrap: TextWrapping { max_width: w, ..Default::default() }, ..Default::default() };
    for b in bits {
        let font = match b.style {
            Style::Code => FontId::monospace(SIZE - 1.0),
            Style::Strong => theme::bold(SIZE),
            Style::Plain if head => theme::bold(SIZE - 1.0),
            Style::Plain => FontId::proportional(SIZE),
        };
        let color = match (&b.link, b.style) {
            (Some(_), _) => theme::LINK,
            (_, Style::Strong) => theme::BRIGHT,
            (_, Style::Code) => theme::CODE,
            _ => ink,
        };
        let background = if b.style == Style::Code { theme::RAISED } else { Color32::TRANSPARENT };
        let f = TextFormat { font_id: font, color, background, line_height: Some(19.0), ..Default::default() };
        job.append(&b.text, 0.0, f);
    }
    let links = bits.iter().any(|b| b.link.is_some());
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (r, resp) = ui.allocate_exact_size(g.size(), if links { Sense::click() } else { Sense::hover() });
    resp.says(g.text());
    ui.painter().galley(r.min, g.clone(), ink);
    let Some(p) = resp.hover_pos().filter(|_| links) else { return };
    let mut at = g.cursor_from_pos(p - r.min).index.0;
    let over = bits.iter().find(|b| {
        let n = b.text.chars().count();
        let inside = at < n;
        at = at.saturating_sub(n);
        inside
    });
    if let Some(to) = over.and_then(|b| b.link.as_ref()) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if resp.clicked() {
            *hit = Some(to.clone());
        }
    }
}
/// Kommentare gedämpft, Überschriften von Tabellen hell
fn code(t: &str, w: f32) -> LayoutJob {
    let mut job = LayoutJob { wrap: TextWrapping { max_width: w, ..Default::default() }, ..Default::default() };
    let mut put = |t: &str, color| {
        job.append(
            t,
            0.0,
            TextFormat { line_height: Some(17.5), ..TextFormat::simple(FontId::monospace(12.0), color) },
        );
    };
    for l in t.lines() {
        let at = comment(l).unwrap_or(l.len());
        let ink = if l.trim_start().starts_with('[') { theme::ACCENT } else { theme::TEXT };
        put(&l[..at], ink);
        put(&l[at..], theme::FAINT);
        put("\n", ink);
    }
    job
}
/// Wo in dieser Zeile ein Kommentar beginnt, außerhalb von Anführungszeichen
fn comment(l: &str) -> Option<usize> {
    let mut quoted = false;
    let b = l.as_bytes();
    (0..b.len()).find(|&i| {
        quoted ^= b[i] == b'"';
        let free = !quoted && (i == 0 || b[i - 1] == b' ');
        free && (b[i] == b'#' || l[i..].starts_with("-- ") || l[i..].starts_with("// "))
    })
}
