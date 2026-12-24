//! Den Graphen malen: erst das Raster, dann die Linien, dann die Kästen.
use super::{Edge, Graph, HEAD, Mood, ROW, Screen};
use crate::theme::{self, widgets};
use egui::{Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, epaint::CubicBezierShape, pos2, vec2};

type One = Option<usize>;
/// `lit`: Linie, die leuchtet
pub fn all(ui: &Ui, g: &Graph, s: Screen, pick: One, over: One, lit: One, mood: impl Fn(usize) -> Mood) {
    let p = ui.painter_at(s.area);
    p.rect_filled(s.area, 0.0, theme::WELL);
    dots(&p, s);
    let near = |e: &Edge| [pick, over].contains(&Some(e.from)) || [pick, over].contains(&Some(e.to));
    // Was mit dem Gewählten zu tun hat, liegt oben
    for first in [false, true] {
        for e in g.edges.iter().filter(|e| near(e) == first) {
            line(&p, g, s, e, if first { theme::ACCENT } else { theme::FAINT });
        }
    }
    if let Some(e) = lit.and_then(|i| g.edges.get(i)) {
        line(&p, g, s, e, theme::GOOD);
    }
    for i in 0..g.nodes.len() {
        let r = s.rect(g.rect(i));
        if r.intersects(s.area) {
            node(ui, &p, g, s, i, r, [pick == Some(i), over == Some(i)], mood(i));
        }
    }
}
fn dots(p: &egui::Painter, s: Screen) {
    let mut step = 28.0;
    while step * s.zoom < 14.0 {
        step *= 2.0;
    }
    let from = s.back(s.area.min);
    let (x0, y0) = ((from.x / step).ceil() * step, (from.y / step).ceil() * step);
    let (nx, ny) = (s.area.width() / s.zoom / step, s.area.height() / s.zoom / step);
    for ix in 0..=nx as i32 {
        for iy in 0..=ny as i32 {
            let q = s.at(pos2(x0 + ix as f32 * step, y0 + iy as f32 * step));
            p.rect_filled(Rect::from_center_size(q, vec2(1.0, 1.0)), 0.0, theme::LINE);
        }
    }
}
/// Von der rechten Seite einer Zeile an den Kopf des Ziels, oder an eine seiner Zeilen
fn line(p: &egui::Painter, g: &Graph, s: Screen, e: &Edge, ink: Color32) {
    let (a, b) = (g.rect(e.from), g.rect(e.to));
    let y = |of: Rect, row: Option<usize>| {
        row.map_or(of.top() + HEAD / 2.0, |r| of.top() + HEAD + 3.0 + (r as f32 + 0.5) * ROW)
    };
    let (from, to) = (s.at(pos2(a.right(), y(a, e.row))), s.at(pos2(b.left(), y(b, e.into))));
    curve(p, s, (from, to), ink, e.maybe);
    if e.row.is_some() {
        p.circle_filled(from, 2.6 * s.zoom.max(0.6), ink);
    }
}
pub fn curve(p: &egui::Painter, s: Screen, (from, to): (Pos2, Pos2), ink: Color32, maybe: bool) {
    let far = ((to.x - from.x).abs() * 0.5).clamp(30.0 * s.zoom, 160.0 * s.zoom);
    // Ein Weg zurück geht in einem Bogen unter oder über den Kästen her
    let bow = if to.x < from.x { (from.x - to.x) * 0.25 * if to.y > from.y { -1.0 } else { 1.0 } } else { 0.0 };
    let points = [from, from + vec2(far, bow), to + vec2(-far, bow), to];
    let stroke = Stroke::new((1.6 * s.zoom).clamp(1.0, 2.2), ink);
    let curve = CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke);
    if maybe {
        let path: Vec<Pos2> = (0..=40).map(|k| curve.sample(k as f32 / 40.0)).collect();
        p.extend(Shape::dashed_line(&path, stroke, 5.0, 4.0));
    } else {
        p.add(curve);
    }
    let w = 5.0 * s.zoom.max(0.6);
    let tip = vec![to, to + vec2(-w * 1.6, -w), to + vec2(-w * 1.6, w)];
    p.add(Shape::convex_polygon(tip, ink, Stroke::NONE));
}
#[allow(clippy::too_many_arguments)]
fn node(ui: &Ui, p: &egui::Painter, g: &Graph, s: Screen, i: usize, r: Rect, on: [bool; 2], mood: Mood) {
    let n = &g.nodes[i];
    let z = s.zoom;
    let round = (6.0 * z).round() as u8;
    let (edge, head) = match (on, mood) {
        ([true, _], _) => (theme::ACCENT, theme::SELECT),
        (_, Mood::Live) => (theme::GOOD, theme::GOOD.gamma_multiply(0.35)),
        (_, Mood::Bad) => (theme::BAD, theme::BAD.gamma_multiply(0.3)),
        ([_, true], _) => (theme::WEAK, theme::HOVER),
        (_, Mood::Seen) => (theme::GOOD.gamma_multiply(0.5), theme::RAISED),
        _ => (theme::EDGE, theme::RAISED),
    };
    let ghost = mood == Mood::Ghost;
    p.rect_filled(r.translate(vec2(0.0, 3.0 * z)), round, theme::shade(90));
    p.rect_filled(r, round, if ghost { theme::WELL } else { theme::PANEL });
    let top = r.with_max_y(r.top() + HEAD * z);
    let up = egui::CornerRadius { nw: round, ne: round, sw: 0, se: 0 };
    p.rect_filled(top, if n.rows.is_empty() { round.into() } else { up }, if ghost { theme::WELL } else { head });
    p.rect_stroke(r, round, Stroke::new(if on[0] || mood == Mood::Live { 1.8 } else { 1.0 }, edge), StrokeKind::Inside);
    // Halbe Größen genügen, sonst entstünde beim Zoomen für jede Stufe eine eigene Schrift
    let font = |x: f32| (x * z * 2.0).round() / 2.0;
    let ink = if ghost { theme::WEAK } else { theme::BRIGHT };
    if z < 0.42 {
        // Überblick: nur der Name, aber lesbar
        let t = widgets::cut(ui, &n.title, 10.0, ink, r.width() - 4.0);
        let high = r.height().max(t.size().y);
        p.galley(r.center_top() + vec2(-t.size().x, (high - t.size().y).min(3.0)) / 2.0, t, ink);
        return;
    }
    let left = top.left_center();
    p.text(left + vec2(8.0 * z, 0.0), Align2::LEFT_CENTER, n.icon, FontId::proportional(font(13.0)), theme::WEAK);
    let tail = widgets::cut(ui, &n.tail, font(11.0), theme::WEAK, 90.0 * z);
    let room = r.width() - 40.0 * z - tail.size().x;
    let t = widgets::cut(ui, &n.title, font(12.5), ink, room);
    p.galley(left + vec2(27.0 * z, -t.size().y / 2.0), t, ink);
    let end = top.right_center() - vec2(8.0 * z + tail.size().x, tail.size().y / 2.0);
    p.galley(end, tail, theme::WEAK);
    if z < 0.45 {
        // Zu klein zum Lesen: Balken zeigen, wie viel darin steht
        for (k, row) in n.rows.iter().enumerate() {
            let at = r.left_top() + vec2(10.0, HEAD + 3.0 + (k as f32 + 0.35) * ROW) * z;
            let w = (row.text.chars().count() as f32 * 5.5).min(super::WIDTH - 24.0);
            p.rect_filled(Rect::from_min_size(at, vec2(w, 5.0) * z), 1.0, row.ink.gamma_multiply(0.35));
        }
        return;
    }
    for (k, row) in n.rows.iter().enumerate() {
        let at = r.left_top() + vec2(9.0, HEAD + 3.0 + (k as f32 + 0.5) * ROW) * z;
        let icon = FontId::proportional(font(11.5));
        p.text(at, Align2::LEFT_CENTER, row.icon, icon, row.ink.gamma_multiply(0.8));
        let t = widgets::cut(ui, &row.text, font(11.5), row.ink, r.width() - 34.0 * z);
        p.galley(at + vec2(17.0 * z, -t.size().y / 2.0), t, row.ink);
    }
}
