use super::{chart, state::Profile, tint};
use crate::named::Named;
use crate::theme::{self, widgets};
use egui::{Align2, Color32, FontId, Rect, Role, ScrollArea, Sense, Ui, pos2, vec2};
use skald_profile::{By, Item, Kind, Lane, list};

const LINE: f32 = 19.0;
const COLUMN: f32 = 54.0;
const ORDER: [(By, &str, &str); 3] = [
    (By::Own, "own", "Time of this part alone, without the parts inside it"),
    (By::Whole, "whole", "Time of this part with everything inside it"),
    (By::Longest, "longest", "The longest time it took in one frame"),
];

pub fn ui(ui: &mut Ui, p: &mut Profile) -> Option<String> {
    let was = p.was.as_ref().map(|w| &w.rows[..]);
    let items = list(&p.listed(), was, p.by);
    head(ui, p);
    let top = items.iter().map(|i| of(i, p.by)).fold(0.1, f32::max);
    let mut go = None;
    ScrollArea::vertical().auto_shrink(false).show_rows(ui, LINE, items.len(), |ui, seen| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for i in &items[seen] {
            if let (true, Kind::Line(at)) = (row(ui, i, p.by, top), i.kind) {
                go = Some(at.to_string());
            }
        }
    });
    go
}
fn of(i: &Item, by: By) -> f32 {
    match by {
        By::Own => i.own,
        By::Whole => i.whole,
        By::Longest => i.longest,
    }
}
fn head(ui: &mut Ui, p: &mut Profile) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    let g = ui.painter().clone();
    let font = FontId::proportional(11.0);
    g.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, "Part", font.clone(), theme::weak());
    if p.was.is_some() {
        let at = pos2(r.right() - 10.0 - 3.0 * COLUMN, r.center().y);
        g.text(at, Align2::RIGHT_CENTER, "change", font.clone(), theme::weak());
    }
    for (k, (by, title, tip)) in ORDER.into_iter().enumerate() {
        let right = r.right() - 10.0 - (2 - k) as f32 * COLUMN;
        let cell = Rect::from_min_max(pos2(right - COLUMN + 6.0, r.top()), pos2(right, r.bottom()));
        let resp = ui.interact(cell, ui.scope_id().with(title), Sense::click());
        resp.named(Role::Button, &format!("Sort by {title}")).on(p.by == by);
        let ink = if p.by == by || resp.hovered() { theme::bright() } else { theme::weak() };
        g.text(pos2(right, r.center().y), Align2::RIGHT_CENTER, title, font.clone(), ink);
        if resp.on_hover_text(format!("{tip}. Click to sort by it")).clicked() {
            p.by = by;
        }
    }
}
fn change(d: f32) -> Color32 {
    match d {
        d if d.abs() < 0.05 => theme::faint(),
        d if d > 0.0 => theme::bad(),
        _ => theme::good(),
    }
}
fn row(ui: &mut Ui, i: &Item, by: By, top: f32) -> bool {
    let line = matches!(i.kind, Kind::Line(_));
    let sense = if line { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), sense);
    let name = if line { i.path.as_str() } else { i.name };
    let role = if line { Role::Link } else { Role::Label };
    resp.named(role, name);
    let g = ui.painter_at(r);
    if resp.hovered() {
        theme::back(&g, r, theme::hover());
    }
    let lane = if let Kind::Part(l) = i.kind { l } else { Lane::Main };
    let long = (of(i, by) / top).min(1.0) * (r.width() - 24.0);
    let bar = Rect::from_min_size(r.min + vec2(6.0, 1.0), vec2(long, LINE - 2.0));
    g.rect_filled(bar, 2.0, tint(lane, i.group, i.name).gamma_multiply(0.22));
    let side = Rect::from_min_size(r.min + vec2(6.0, 1.0), vec2(2.0, LINE - 2.0));
    g.rect_filled(side, 0.0, if lane == Lane::Card { chart::GPU } else { chart::CPU });
    let (left, ink) = if line { (26.0, theme::weak()) } else { (14.0, theme::text()) };
    let columns = if i.was.is_some() { 4.0 } else { 3.0 };
    let t = widgets::cut(ui, name, 11.5, ink, r.width() - left - 16.0 - columns * COLUMN);
    g.galley(r.left_center() + vec2(left, -t.size().y / 2.0), t, ink);
    let num = |k: f32, t: String, ink| {
        let at = pos2(r.right() - 10.0 - k * COLUMN, r.center().y);
        g.text(at, Align2::RIGHT_CENTER, t, FontId::proportional(11.5), ink);
    };
    for (k, (b, ..)) in ORDER.into_iter().enumerate() {
        let ink = if b == by { theme::bright() } else { theme::weak() };
        num((2 - k) as f32, format!("{:.2}", of(i, b)), ink);
    }
    if let Some(d) = i.by() {
        num(3.0, format!("{d:+.2}"), change(d));
    }
    let place = match i.kind {
        Kind::Line(at) => return resp.on_hover_text(format!("Open {at}")).clicked(),
        Kind::Part(Lane::Card) => "Graphics card",
        Kind::Part(_) => i.group.title(),
    };
    resp.on_hover_text(format!("{place}: {}", i.path));
    false
}
