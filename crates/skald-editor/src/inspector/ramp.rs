//! Ein Farbverlauf aus `[Stelle, r, g, b, Deckung]`: Balken mit Marken zum Ziehen, darunter die gewählte Marke.
use super::{form::Change, value::tidy};
use crate::named::Named;
use crate::theme::{self, ROW, icons, widgets};
use egui::{
    Color32, DragValue, Mesh, PointerButton, Rect, Rgba, Sense, Shape, Stroke, StrokeKind, Ui, epaint::Vertex, pos2,
    vec2,
};
use skald_edit::{Value, json};

type Stop = [f32; 5];

fn read(v: &Value) -> Vec<Stop> {
    let one = |p: &Value| std::array::from_fn(|i| p[i].as_f64().unwrap_or(if i == 4 { 1.0 } else { 0.0 }) as f32);
    v.as_array().map(|a| a.iter().map(one).collect()).unwrap_or_default()
}
fn write(p: &[Stop]) -> Change {
    let fine = |v: f32| tidy((v as f64 * 1e3).round() / 1e3);
    Change::All(p.iter().map(|p| Value::Array(p.iter().map(|v| fine(*v)).collect())).collect())
}
/// Farbe an einer Stelle
fn at(p: &[Stop], t: f32) -> Stop {
    let k = p.partition_point(|s| s[0] <= t);
    let (Some(a), Some(b)) = (p.get(k.wrapping_sub(1)), p.get(k)) else {
        let mut s = p.get(k).or(p.last()).copied().unwrap_or([0.0, 1.0, 1.0, 1.0, 1.0]);
        s[0] = t;
        return s;
    };
    let u = (t - a[0]) / (b[0] - a[0]).max(1e-6);
    std::array::from_fn(|i| if i == 0 { t } else { a[i] + (b[i] - a[i]) * u })
}
/// Was über 1 leuchtet, zeigt der Balken so hell, wie es geht
fn paint(s: &Stop, alpha: f32) -> Color32 {
    let top = s[1].max(s[2]).max(s[3]).max(1.0);
    Rgba::from_rgba_unmultiplied(s[1] / top, s[2] / top, s[3] / top, alpha).into()
}

pub fn ui(ui: &mut Ui, v: &Value, same: bool) -> Option<Change> {
    if !same {
        ui.weak("different colours");
        return None;
    }
    let mut p = read(v);
    if p.is_empty() {
        let start = [[0.0, 1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0, 1.0]];
        return ui.button("Change colour over time").clicked().then(|| write(&start));
    }
    ui.vertical(|ui| {
        let id = ui.scope_id().with("stop");
        let mut k = ui.data(|d| d.get_temp(id)).unwrap_or(0usize).min(p.len() - 1);
        let bar = bar(ui, &mut p, &mut k);
        let k = k.min(p.len() - 1);
        ui.data_mut(|d| d.insert_temp(id, k));
        let line = chosen(ui, &mut p, k);
        (bar || line).then(|| write(&p))
    })
    .inner
}
fn bar(ui: &mut Ui, p: &mut Vec<Stop>, k: &mut usize) -> bool {
    let (all, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Colors over the time").holds(&format!("{} stops", p.len()));
    let r = Rect::from_min_max(all.min + vec2(6.0, 2.0), all.max - vec2(6.0, 12.0));
    let time = |x: f32| ((x - r.left()) / r.width()).clamp(0.0, 1.0);
    let mut changed = false;
    if let Some(m) = resp.interact_pointer_pos() {
        let near = |p: &[Stop], x: f32| {
            let far = |k: usize| (r.left() + r.width() * p[k][0] - x).abs();
            (0..p.len()).filter(|k| far(*k) < 8.0).min_by(|a, b| far(*a).total_cmp(&far(*b)))
        };
        let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(m);
        if resp.double_clicked() || resp.secondary_clicked() {
            match near(p, m.x) {
                Some(i) if p.len() > 1 => drop(p.remove(i)),
                Some(_) => {}
                None => {
                    let new = at(p, time(m.x));
                    *k = p.partition_point(|s| s[0] <= new[0]);
                    p.insert(*k, new);
                }
            }
            changed = true;
        } else if resp.drag_started_by(PointerButton::Primary) || resp.clicked() {
            *k = near(p, from.x).unwrap_or(*k);
        } else if resp.dragged_by(PointerButton::Primary) {
            let lo = k.checked_sub(1).map_or(0.0, |i| p[i][0]);
            let hi = p.get(*k + 1).map_or(1.0, |s| s[0]);
            p[*k][0] = time(m.x).max(lo).min(hi);
            changed = true;
        }
    }
    draw(ui, r, p, *k);
    resp.on_hover_text_at_pointer("Drag a mark. Double click adds one or takes it away");
    changed
}
fn draw(ui: &Ui, r: Rect, p: &[Stop], k: usize) {
    let g = ui.painter();
    // Karos darunter zeigen, wie durchsichtig es ist
    let size = r.height() / 2.0;
    for i in 0..(r.width() / size).ceil() as i32 {
        for j in 0..2 {
            let c = Rect::from_min_size(r.min + vec2(i as f32, j as f32) * size, vec2(size, size)).intersect(r);
            g.rect_filled(c, 0.0, if (i + j) % 2 == 0 { Color32::from_gray(58) } else { Color32::from_gray(34) });
        }
    }
    let mut m = Mesh::default();
    let mut times: Vec<f32> = p.iter().map(|s| s[0]).chain([0.0, 1.0]).collect();
    // Zwischen zwei Marken mischt die Karte in ihrem Farbraum, darum in kleinen Stücken
    times.extend((1..32).map(|i| i as f32 / 32.0));
    times.sort_by(f32::total_cmp);
    for (i, t) in times.iter().enumerate() {
        let s = at(p, *t);
        for y in [r.top(), r.bottom()] {
            let pos = pos2(r.left() + r.width() * t, y);
            m.vertices.push(Vertex { pos, uv: egui::epaint::WHITE_UV, color: paint(&s, s[4].clamp(0.0, 1.0)) });
        }
        if i > 0 {
            let n = i as u32 * 2;
            m.indices.extend([n - 2, n - 1, n, n - 1, n + 1, n]);
        }
    }
    g.add(Shape::mesh(m));
    g.rect_stroke(r, 2.0, Stroke::new(1.0, theme::LINE), StrokeKind::Outside);
    for (i, s) in p.iter().enumerate() {
        let x = r.left() + r.width() * s[0];
        let line = Stroke::new(if i == k { 2.0 } else { 1.0 }, if i == k { theme::ACCENT } else { theme::EDGE });
        let tip = [pos2(x, r.bottom() - 1.0), pos2(x + 5.0, r.bottom() + 9.0), pos2(x - 5.0, r.bottom() + 9.0)];
        g.add(Shape::convex_polygon(tip.into(), paint(s, 1.0), line));
    }
}
/// Farbe, Deckung und Stelle der gewählten Marke
fn chosen(ui: &mut Ui, p: &mut Vec<Stop>, k: usize) -> bool {
    let old = p[k];
    let mut gone = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = ui.available_width() - 24.0;
        let s = &mut p[k];
        let top = s[1].max(s[2]).max(s[3]).max(1.0);
        let mut c = [s[1] / top, s[2] / top, s[3] / top];
        ui.spacing_mut().interact_size = vec2(w * 0.34, 18.0);
        if egui::color_picker::color_edit_button_rgb(ui, &mut c).changed() {
            (s[1], s[2], s[3]) = (c[0] * top, c[1] * top, c[2] * top);
        }
        let one = |ui: &mut Ui, v: &mut f32, tip: &str| {
            let d = DragValue::new(v).range(0.0..=1.0).speed(0.005).max_decimals(3);
            // Ansehen allein ändert nichts: Eine Deckung über 1 darf in der Datei stehen
            let d = d.clamp_existing_to_range(false);
            ui.add_sized(vec2(w * 0.33 - 4.0, ROW - 2.0), d).on_hover_text(tip);
        };
        one(ui, &mut s[4], "Opacity");
        one(ui, &mut s[0], "When: 0 = born, 1 = gone");
        gone = widgets::mini(ui, icons::TRASH, "Remove this mark").clicked();
    });
    if p[k][0] != old[0] {
        let lo = k.checked_sub(1).map_or(0.0, |i| p[i][0]);
        let hi = p.get(k + 1).map_or(1.0, |s| s[0]);
        // Kein `clamp`: In einer Datei von Hand können Marken auch vor 0 liegen
        p[k][0] = p[k][0].max(lo).min(hi);
    }
    let changed = p[k] != old;
    if gone && p.len() > 1 {
        p.remove(k);
        return true;
    }
    changed
}
/// Sieht diese Liste wie ein Farbverlauf aus?
pub fn fits(v: &Value) -> bool {
    let Some(a) = v.as_array().filter(|a| a.len() > 1) else { return false };
    let row = |p: &Value| p.as_array().is_some_and(|p| p.len() == 5 && p.iter().all(|x| x.is_number()));
    let rise = |w: &[Value]| w[0][0].as_f64() <= w[1][0].as_f64();
    a.iter().all(row) && a.windows(2).all(rise) && a[a.len() - 1][0] == json!(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colours_between_two_marks_are_mixed() {
        let p = [[0.0, 0.0, 0.0, 0.0, 1.0], [0.5, 1.0, 2.0, 0.0, 0.0]];
        assert_eq!(at(&p, 0.25), [0.25, 0.5, 1.0, 0.0, 0.5]);
        assert_eq!(at(&p, 0.9), [0.9, 1.0, 2.0, 0.0, 0.0]);
    }
    #[test]
    fn a_list_of_marks_is_recognised() {
        assert!(fits(&json!([[0, 1, 1, 1, 1], [1, 0.5, 0.25, 0.2, 1]])));
        assert!(!fits(&json!([[0, 1, 1, 1, 1], [5, 0.5, 0.25, 0.2, 1]])));
        assert!(!fits(&json!([[0, 1], [1, 2]])));
    }
}
