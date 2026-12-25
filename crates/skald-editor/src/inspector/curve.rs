//! Eine Kurve durch Punkte `[x, y]` zum Ziehen: Farbkurven, Größe über das Leben, Kennlinien. Darunter die Zahlen.
use super::{form::Change, points, value::tidy};
use crate::named::Named;
use crate::theme;
use egui::{Align2, FontId, PointerButton, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use skald_edit::{Value, json};

const HIGH: f32 = 104.0;
/// So nah an einem Punkt ist er gemeint
const NEAR: f32 = 10.0;

/// Beim Ziehen bleibt der Ausschnitt stehen, sonst liefe der Punkt vor der Maus davon
#[derive(Clone, Copy)]
struct Held {
    k: usize,
    see: See,
}
/// Welche Werte zu sehen sind: links, rechts, unten, oben
#[derive(Clone, Copy, Debug, PartialEq)]
struct See([f64; 4]);
impl See {
    fn of(p: &[[f64; 2]]) -> Self {
        let most = |i: usize, a: f64, f: fn(f64, f64) -> f64| p.iter().map(|p| p[i]).fold(a, f);
        let (lo, hi) = (most(1, 0.0, f64::min), most(1, 1.0, f64::max));
        // Luft nach oben, damit man einen Punkt höher ziehen kann
        let air = if hi > 1.0 { (hi - lo) * 0.15 } else { 0.0 };
        Self([most(0, 0.0, f64::min), most(0, 1.0, f64::max), lo - if lo < 0.0 { air } else { 0.0 }, hi + air])
    }
    fn to(&self, r: Rect, p: [f64; 2]) -> Pos2 {
        let [a, b, lo, hi] = self.0;
        let (x, y) = ((p[0] - a) / (b - a), (p[1] - lo) / (hi - lo));
        pos2(r.left() + r.width() * x as f32, r.bottom() - r.height() * y as f32)
    }
    fn from(&self, r: Rect, p: Pos2) -> [f64; 2] {
        let [a, b, lo, hi] = self.0;
        let (x, y) = ((p.x - r.left()) / r.width(), (r.bottom() - p.y) / r.height());
        [a + (b - a) * x.clamp(0.0, 1.0) as f64, lo + (hi - lo) * y.clamp(0.0, 1.0) as f64]
    }
}
fn read(v: &Value) -> Vec<[f64; 2]> {
    let one = |p: &Value| [0, 1].map(|i| p[i].as_f64().unwrap_or(0.0));
    v.as_array().map(|a| a.iter().map(one).collect()).unwrap_or_default()
}
fn write(p: &[[f64; 2]]) -> Change {
    let fine = |v: f64| tidy((v * 1e3).round() / 1e3);
    Change::All(p.iter().map(|p| json!([fine(p[0]), fine(p[1])])).collect())
}
/// An diese Stelle, aber nicht an den Nachbarn vorbei
fn moved(p: &mut [[f64; 2]], k: usize, to: [f64; 2]) {
    let lo = k.checked_sub(1).map_or(f64::MIN, |i| p[i][0]);
    let hi = p.get(k + 1).map_or(f64::MAX, |q| q[0]);
    // Kein `clamp`: In einer Datei von Hand können die Nachbarn verkehrt herum stehen
    p[k] = [to[0].max(lo).min(hi), to[1]];
}

/// `start`: womit eine leere Kurve anfängt
pub fn ui(
    ui: &mut Ui,
    v: &Value,
    names: &'static [&'static str],
    start: &'static [[f32; 2]],
    same: bool,
) -> Option<Change> {
    let mut p = read(v);
    if p.is_empty() && same {
        return ui.button("Draw a curve").clicked().then(|| {
            let start: Vec<_> = start.iter().map(|p| p.map(|v| v as f64)).collect();
            write(&start)
        });
    }
    ui.vertical(|ui| {
        let drawn = same.then(|| canvas(ui, &mut p, names)).flatten();
        points::ui(ui, v, names, same).or(drawn)
    })
    .inner
}
fn canvas(ui: &mut Ui, p: &mut Vec<[f64; 2]>, names: &[&str]) -> Option<Change> {
    let (all, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Curve").holds(&format!("{} points", p.len()));
    let r = all.shrink2(vec2(8.0, 8.0));
    let id = resp.id.with("held");
    let held = ui.data(|d| d.get_temp::<Held>(id));
    let see = held.map_or_else(|| See::of(p), |h| h.see);
    let mouse = resp.interact_pointer_pos().or(resp.hover_pos());
    let near = |p: &[[f64; 2]], m: Pos2| {
        let far = |k: usize| see.to(r, p[k]).distance(m);
        (0..p.len()).filter(|k| far(*k) < NEAR).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    };
    let mut out = None;
    if let Some(m) = ui.input(|i| i.pointer.press_origin()).filter(|_| resp.drag_started_by(PointerButton::Primary))
        && let Some(k) = near(p, m)
    {
        ui.data_mut(|d| d.insert_temp(id, Held { k, see }));
    } else if let (Some(h), Some(m)) = (held, mouse) {
        if resp.dragged() && h.k < p.len() {
            moved(p, h.k, see.from(r, m));
            out = Some(write(p));
        } else {
            ui.data_mut(|d| d.remove::<Held>(id));
        }
    } else if held.is_some() {
        ui.data_mut(|d| d.remove::<Held>(id));
    }
    let over = held.map(|h| h.k).or_else(|| near(p, mouse?));
    if let Some(m) = mouse {
        let gone = resp.secondary_clicked() || resp.double_clicked();
        match over {
            Some(k) if gone && p.len() > 1 => {
                p.remove(k);
                out = Some(write(p));
            }
            None if resp.double_clicked() => {
                let q = see.from(r, m);
                p.insert(p.partition_point(|x| x[0] <= q[0]), q);
                out = Some(write(p));
            }
            _ => {}
        }
    }
    draw(ui, all, r, see, p, over);
    let words = over.filter(|k| *k < p.len()).map(|k| {
        let n = |i: usize| names.get(i).copied().unwrap_or("");
        format!("{} {:.3}   {} {:.3}", n(0), p[k][0], n(1), p[k][1])
    });
    if let Some(t) = words {
        let at = all.right_top() + vec2(-8.0, 5.0);
        ui.painter().text(at, Align2::RIGHT_TOP, t, FontId::monospace(10.5), theme::BRIGHT);
    }
    resp.on_hover_text_at_pointer("Drag a point. Double click adds one or takes it away");
    out
}
fn draw(ui: &Ui, all: Rect, r: Rect, see: See, p: &[[f64; 2]], over: Option<usize>) {
    let g = ui.painter().with_clip_rect(all);
    g.rect(all, 4.0, theme::WELL, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    let faint = Stroke::new(1.0, theme::LINE.gamma_multiply(0.6));
    for i in 1..4 {
        let k = i as f32 / 4.0;
        g.vline(r.left() + r.width() * k, all.y_range(), faint);
        g.hline(all.x_range(), r.top() + r.height() * k, faint);
    }
    let mut line: Vec<Pos2> = p.iter().map(|q| see.to(r, *q)).collect();
    let dots = line.clone();
    // Vor dem ersten und nach dem letzten Punkt gilt deren Wert weiter
    if let (Some(a), Some(b)) = (dots.first(), dots.last()) {
        line.insert(0, pos2(all.left(), a.y));
        line.push(pos2(all.right(), b.y));
    }
    g.line(line, Stroke::new(1.6, theme::ACCENT));
    for (k, d) in dots.into_iter().enumerate() {
        let (size, ink) = if over == Some(k) { (5.0, theme::BRIGHT) } else { (3.6, theme::ACCENT) };
        g.circle(d, size, ink, Stroke::new(1.0, theme::WELL));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_point_stays_between_its_neighbours() {
        let mut p = vec![[0.0, 1.0], [0.5, 2.0], [1.0, 3.0]];
        moved(&mut p, 1, [4.0, 5.0]);
        assert_eq!(p[1], [1.0, 5.0]);
        moved(&mut p, 0, [-3.0, 0.0]);
        assert_eq!(p[0], [-3.0, 0.0]);
    }
    #[test]
    fn what_is_drawn_can_be_grabbed() {
        let r = Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 100.0));
        for p in [vec![[0.0, 0.0], [1.0, 1.0]], vec![[0.0, -2.0], [30.0, 400.0]]] {
            let see = See::of(&p);
            for q in p {
                let back = see.from(r, see.to(r, q));
                assert!((back[0] - q[0]).abs() < 1e-3 && (back[1] - q[1]).abs() < 1e-3, "{q:?} {back:?}");
            }
        }
        assert_eq!(See::of(&[[0.0, 0.2]]), See([0.0, 1.0, 0.0, 1.0]));
    }
}
