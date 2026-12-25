//! Eine Figur aus Teilen auf der Bühne: ihre Teile, darüber die Knochen. Ein Knochen lässt sich an seinem Ende drehen,
//! das schreibt einen Schlüssel in die Bewegung.
use super::{
    keys,
    read::{Doc, Sort},
    stage,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    flat2d::{Art, table::Screen},
    theme,
};
use egui::{
    Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, epaint::Vertex, pos2, vec2,
};
use glam::{Mat2, Vec2};
use skald_core::{
    flat::Drawn,
    scene::flat2d::{
        Sheet,
        puppet::{Local, Place, Puppet},
    },
};
use skald_edit::json;

/// So nah muss die Maus einem Knochen kommen
const NEAR: f32 = 9.0;

/// Platz für die Figur, auch mit ausgestreckten Armen
pub fn room(p: &Puppet) -> Rect {
    let [l, b, r, t] = p.bounds();
    let m = Rect::from_min_max(pos2(l, -t), pos2(r, -b));
    m.expand(m.size().max_elem() * 0.15)
}
/// Die Figur zählt nach oben, das Bild nach unten
fn flip(v: Vec2) -> Pos2 {
    pos2(v.x, -v.y)
}
pub fn ui(ui: &Ui, cx: &mut Cx, doc: &Doc, d: &Drawn, art: &Art, (v, r, g): (&Screen, &Response, &Painter)) {
    let (s, run) = (&d.sheet, &cx.ed.flat.figs.run);
    let (Some(p), Some(rig)) = (&s.puppet, &run.rig) else { return };
    let places = rig.places(p, &run.play, &s.clips);
    let shown: Vec<Option<usize>> = (0..p.parts.len()).map(|i| rig.shown(p, i, &run.play, &s.clips)).collect();
    let pick = cx.ed.flat.figs.pick.clone();
    let mut m = Mesh::with_texture(art.tex.id());
    let mut frame = None;
    for (i, own) in shown.iter().enumerate() {
        let Some(q) = own.map(|o| corners(p, i, o, &places)) else { continue };
        let q = q.map(|c| v.at(flip(c)));
        part(&mut m, s, art, p.parts[own.unwrap()].cell, q);
        if pick.as_ref().is_some_and(|k| k.0 == Sort::Part && k.1 == p.parts[i].name) {
            frame = Some(q);
        }
    }
    g.add(Shape::mesh(m));
    if let Some(q) = frame {
        g.add(Shape::closed_line(q.to_vec(), Stroke::new(1.6, theme::ACCENT)));
    }
    if cx.ed.flat.figs.bare {
        if r.clicked() {
            stage::back(cx, doc);
        }
        return;
    }
    let ends: Vec<[Pos2; 2]> =
        (0..p.bones.len()).map(|i| [places[i].at, p.end(i, &places)].map(|q| v.at(flip(q)))).collect();
    let over = r.hover_pos().and_then(|m| nearest(m, &ends));
    let own = pick.filter(|k| k.0 == Sort::Bone).and_then(|k| p.bone(&k.1));
    for (i, e) in ends.iter().enumerate() {
        let ink = match (own == Some(i), over == Some(i)) {
            (true, _) => theme::ACCENT,
            (_, true) => theme::BRIGHT,
            _ => theme::WEAK.gamma_multiply(0.75),
        };
        bone(g, *e, ink, own == Some(i));
    }
    for i in own.into_iter().chain(over) {
        let at = ends[i][0] + (ends[i][1] - ends[i][0]) * 0.5 + vec2(9.0, -9.0);
        g.text(
            at + vec2(1.0, 1.0),
            Align2::LEFT_BOTTOM,
            &p.bones[i].name,
            FontId::proportional(12.0),
            theme::shade(220),
        );
        g.text(at, Align2::LEFT_BOTTOM, &p.bones[i].name, FontId::proportional(12.0), theme::BRIGHT);
    }
    if r.clicked() {
        match over {
            Some(i) => stage::choose(cx, Sort::Bone, &p.bones[i].name),
            None => stage::back(cx, doc),
        }
    }
    if let Some(i) = own {
        turn(ui, cx, doc, p, i, (v, g, &places));
    }
}
/// Ecken eines Teils, von links oben im Uhrzeigersinn. `shown`: das Teil, dessen Bild dort zu sehen ist
fn corners(p: &Puppet, i: usize, shown: usize, places: &[Place]) -> [Vec2; 4] {
    let (q, b) = (&p.parts[shown], &places[p.parts[i].bone]);
    let m = b.m * Mat2::from_angle(q.angle);
    let (x, y, mid) = (m.x_axis * q.half.x, m.y_axis * q.half.y, b.at + b.m * q.mid);
    [mid - x + y, mid + x + y, mid + x - y, mid - x - y]
}
fn part(m: &mut Mesh, s: &Sheet, art: &Art, cell: usize, q: [Pos2; 4]) {
    let Some(c) = s.atlas.cells.get(cell) else { return };
    let (uv, from) = (art.uv(*c), m.vertices.len() as u32);
    let uvs = [uv.left_top(), uv.right_top(), uv.right_bottom(), uv.left_bottom()];
    m.vertices.extend(q.into_iter().zip(uvs).map(|(pos, uv)| Vertex { pos, uv, color: Color32::WHITE }));
    m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| from + i));
}
fn nearest(m: Pos2, ends: &[[Pos2; 2]]) -> Option<usize> {
    let far = |[a, b]: [Pos2; 2]| {
        let w = b - a;
        let t = ((m - a).dot(w) / w.length_sq().max(1e-3)).clamp(0.0, 1.0);
        (a + w * t).distance(m)
    };
    let all = ends.iter().enumerate().map(|(i, e)| (i, far(*e))).filter(|e| e.1 < NEAR);
    all.min_by(|a, b| a.1.total_cmp(&b.1)).map(|e| e.0)
}
/// Vorn dick, hinten spitz: So sieht man, wo er hängt
fn bone(g: &Painter, [a, b]: [Pos2; 2], ink: Color32, own: bool) {
    let way = b - a;
    let side = way.rot90().normalized() * (way.length() * 0.09).clamp(2.0, 7.0);
    let knee = a + way * 0.18;
    let fill = ink.gamma_multiply(if own { 0.45 } else { 0.22 });
    g.add(Shape::convex_polygon(vec![a, knee + side, b, knee - side], fill, Stroke::new(1.0, ink)));
    g.circle_filled(a, 2.5, ink);
}
/// Griff am Ende des gewählten Knochens
fn turn(ui: &Ui, cx: &mut Cx, doc: &Doc, p: &Puppet, i: usize, (v, g, places): (&Screen, &Painter, &[Place])) {
    let figs = &cx.ed.flat.figs;
    let (name, clip, at) = (&p.bones[i].name, figs.run.play.clip, figs.run.time());
    let own = doc.find(Sort::Motion, &figs.clip).zip(doc.desc.motion.get(&figs.clip));
    let Some((q, d)) = own.filter(|_| !figs.run.on) else { return };
    let end = p.end(i, places);
    let r = ui.interact(
        Rect::from_center_size(v.at(flip(end)), vec2(18.0, 18.0)),
        ui.scope_id().with("turn"),
        Sense::drag(),
    );
    let ink = if r.hovered() || r.dragged() { theme::BRIGHT } else { theme::ACCENT };
    r.named(egui::Role::GraphicsSymbol, &format!("Turn {name}"));
    if let Some(o) = p.reaches.iter().find(|o| o.goal.is_some() && o.bones.contains(&i)) {
        g.circle_stroke(r.rect.center(), 5.0, Stroke::new(1.5, theme::FAINT));
        r.on_hover_text(format!("[reach.{}] turns this bone towards its goal, move the goal instead", o.name));
        return;
    }
    g.circle(r.rect.center(), 5.0, theme::shade(170), Stroke::new(1.8, ink));
    // Was die Bewegung hier sagt, und um wie viel die Maus daneben liegt
    let mut all = vec![Local::default(); p.bones.len()];
    p.motions[clip].apply(at, 1.0, &mut all);
    let now = all[i].turn.to_degrees();
    let m = r.interact_pointer_pos().filter(|_| r.dragged()).map(|m| v.back(m));
    let from = places[i].at;
    if let Some(way) = m.map(|m| Vec2::new(m.x, -m.y) - from).filter(|w| w.length() > 1e-3) {
        // An einem gespiegelten Knochen dreht sich alles andersherum
        let side = if places[i].m.determinant() < 0.0 { -1.0 } else { 1.0 };
        let k = if ui.input(|i| i.modifiers.alt) { 10.0 } else { 1.0 };
        let to = ((now + (end - from).angle_to(way).to_degrees() * side) * k).round() / k;
        if (to - now).abs() > 0.5 / k {
            let old = d.turn.get(name).map(Vec::as_slice).unwrap_or_default();
            let new = keys::with(old, at.min(d.secs), to, d.secs);
            let path = q.path(&format!("turn.{}", crate::data::quoted(name)));
            let label = format!("Turn {name}");
            cx.ed.step(ui.ctx(), &label, |p| p.set(q.id, &path, json!(keys::text(&new))));
        }
    }
    r.on_hover_text(format!("{now:.0}° at {at:.2} s. Drag to turn it, Alt for less than a degree"));
}
