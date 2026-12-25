//! Alle Teile mit ihrer mittleren und längsten Zeit, die teuersten oben, und was sich seit dem Vergleich geändert hat.
use super::{Frame, Profile, chart, ink};
use crate::named::Named;
use crate::theme::{self, widgets};
use egui::{Align2, FontId, Rect, ScrollArea, Sense, Ui, pos2, vec2};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub card: bool,
    pub depth: u8,
    pub name: String,
    pub mean: f32,
    pub longest: f32,
}
impl Row {
    pub fn key(&self) -> String {
        format!("{} {}", if self.card { "card" } else { "cpu" }, self.name)
    }
}
/// Mittel über alle Bilder. Ein Teil, der in manchen fehlt, zählt dort als 0
pub fn means<'f>(frames: impl Iterator<Item = &'f Frame>) -> Vec<Row> {
    let mut at: HashMap<(bool, &str), usize> = HashMap::new();
    let mut rows: Vec<Row> = vec![];
    let mut n = 0;
    for f in frames {
        n += 1;
        for (card, p) in f.cpu.iter().map(|p| (false, p)).chain(f.gpu.iter().map(|p| (true, p))) {
            let i = *at.entry((card, &p.name)).or_insert_with(|| {
                rows.push(Row { card, depth: p.depth, name: p.name.clone(), mean: 0.0, longest: 0.0 });
                rows.len() - 1
            });
            rows[i].mean += p.ms;
            rows[i].longest = rows[i].longest.max(p.ms);
        }
    }
    rows.iter_mut().for_each(|r| r.mean /= n.max(1) as f32);
    rows
}

const LINE: f32 = 19.0;
pub fn ui(ui: &mut Ui, p: &mut Profile) {
    // Angehalten zählt das eine Bild, sonst die letzte Sekunde, damit die Zahlen ruhig stehen
    let mut rows = match p.pick {
        Some(n) => means(p.frames.iter().filter(|f| f.nr == n)),
        None => means(p.frames.iter().rev().take(60).filter(|f| p.base.is_none() || f.nr > p.since)),
    };
    let by = p.by_longest && p.pick.is_none();
    rows.retain(|r| r.longest > 0.004);
    rows.sort_by(|a, b| if by { b.longest.total_cmp(&a.longest) } else { b.mean.total_cmp(&a.mean) });
    let top = rows.first().map_or(1.0, |r| r.mean).max(0.1);
    let all = ui.available_width();
    let font = |s: f32| FontId::proportional(s);
    let (r, resp) = ui.allocate_exact_size(vec2(all, 18.0), Sense::click());
    resp.named(egui::Role::Button, "Sort by the longest time").on(by);
    let g = ui.painter().clone();
    let cols =
        [(all - 118.0, if p.base.is_some() { "change" } else { "" }), (all - 62.0, "ms"), (all - 10.0, "longest")];
    g.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, "Part", font(11.0), theme::WEAK);
    for (x, t) in cols {
        let ink = if (t == "longest") == by && t != "change" { theme::BRIGHT } else { theme::WEAK };
        g.text(pos2(r.left() + x, r.center().y), Align2::RIGHT_CENTER, t, font(11.0), ink);
    }
    if resp.on_hover_text("Click to sort by the longest time").clicked() {
        p.by_longest = !p.by_longest;
    }
    ScrollArea::vertical().auto_shrink(false).show_rows(ui, LINE, rows.len(), |ui, seen| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for i in seen {
            let q = &rows[i];
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::hover());
            resp.says(&q.name);
            let g = ui.painter_at(r);
            if resp.hovered() {
                g.rect_filled(r, 0.0, theme::HOVER);
            }
            let long = (q.mean / top).min(1.0) * (r.width() - 24.0);
            let bar = Rect::from_min_size(r.min + vec2(6.0, 1.0), vec2(long, LINE - 2.0));
            g.rect_filled(bar, 2.0, ink(&q.name).gamma_multiply(0.22));
            let side = Rect::from_min_size(r.min + vec2(6.0, 1.0), vec2(2.0, LINE - 2.0));
            g.rect_filled(side, 0.0, if q.card { chart::GPU } else { chart::CPU });
            let t = widgets::cut(ui, &q.name, 11.5, theme::TEXT, r.width() - 190.0);
            g.galley(r.left_center() + vec2(14.0, -t.size().y / 2.0), t, theme::TEXT);
            let num = |x: f32, t: String, ink| {
                g.text(pos2(r.left() + x, r.center().y), Align2::RIGHT_CENTER, t, font(11.5), ink);
            };
            num(all - 62.0, format!("{:.2}", q.mean), theme::BRIGHT);
            num(all - 10.0, format!("{:.2}", q.longest), theme::WEAK);
            if let Some(b) = &p.base {
                let d = q.mean - b.get(&q.key()).copied().unwrap_or(0.0);
                // Kleine Unterschiede sind Rauschen
                let ink = match d {
                    d if d.abs() < 0.05 => theme::FAINT,
                    d if d > 0.0 => theme::BAD,
                    _ => theme::GOOD,
                };
                num(all - 118.0, format!("{d:+.2}"), ink);
            }
            let place = if q.card { "Graphics card" } else { "Processor" };
            resp.on_hover_text(format!("{place}: {}", q.name));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::frame;
    #[test]
    fn missing_parts_lower_the_mean() {
        let f = [frame(9.0, &[("a", 0, 4.0), ("b", 1, 1.0)]), frame(9.0, &[("a", 0, 2.0)])];
        let r = means(f.iter());
        assert_eq!((r[0].mean, r[0].longest, r[1].mean), (3.0, 4.0, 0.5));
        assert_eq!(r[1].key(), "cpu b");
    }
}
