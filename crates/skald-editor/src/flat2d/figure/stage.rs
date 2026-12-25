//! Die Bühne: das Bild, das gerade zu sehen ist, mit dem Punkt, an dem die Figur steht.
use super::{
    bones,
    read::{Doc, Sort},
};
use crate::named::Named;
use crate::{
    editor::Cx,
    flat2d::{Art, table::Screen},
    inspector::value::tidy,
    theme,
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use skald_core::{flat::Drawn, scene::flat2d::Sheet};
use skald_edit::json;

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, d: &Drawn, art: &Art) {
    let area = ui.available_rect_before_wrap();
    let r = ui.interact(area, ui.scope_id().with("stage"), Sense::click_and_drag());
    r.named(egui::Role::Canvas, "Figure");
    let s = &d.sheet;
    let all = match &s.puppet {
        Some(p) => bones::room(p),
        None => Rect::from_min_size(Pos2::ZERO, vec2(s.size[0], s.size[1])),
    };
    let v = cx.ed.flat.figs.view.run(ui, &r, all);
    let g = ui.painter_at(area);
    g.rect_filled(area, 0.0, theme::WELL);
    let ground = if s.puppet.is_some() { 0.0 } else { doc.desc.foot.unwrap_or(s.foot)[1] };
    let line = Stroke::new(1.0, Color32::from_white_alpha(38));
    g.hline(area.x_range(), v.at(pos2(0.0, ground)).y, line);
    if s.puppet.is_some() {
        bones::ui(ui, cx, doc, d, art, (&v, &r, &g));
    } else {
        painted(cx, s, art, &v, &g);
        foot(ui, cx, doc, s, &v, &g);
        if r.clicked() {
            cx.ed.flat.figs.pick = None;
        }
    }
    let said: Vec<String> = cx.ed.flat.figs.run.said.iter().map(|e| e.0.clone()).collect();
    for (i, t) in said.iter().rev().enumerate() {
        let at = area.right_top() + vec2(-10.0, 8.0 + i as f32 * 18.0);
        let ink = if i == 0 { theme::BRIGHT } else { theme::WEAK };
        g.text(at, Align2::RIGHT_TOP, format!("{}  {t}", theme::icons::FLAG), FontId::proportional(13.0), ink);
    }
}
fn painted(cx: &Cx, s: &Sheet, art: &Art, v: &Screen, g: &Painter) {
    let whole = v.rect(Rect::from_min_size(Pos2::ZERO, vec2(s.size[0], s.size[1])));
    g.rect_filled(whole, 0.0, Color32::from_white_alpha(9));
    let figs = &cx.ed.flat.figs;
    let draw = |cell: u32, ink: Color32| {
        let Some(c) = s.atlas.cells.get(cell as usize) else { return };
        let at = s.shift.get(cell as usize).copied().unwrap_or_default();
        let r = Rect::from_min_size(pos2(at[0], at[1]), vec2(c[2] as f32, c[3] as f32));
        g.image(art.tex.id(), v.rect(r), art.uv(*c), ink);
    };
    // Ein Bild des Bogens allein, solange keine Bewegung gewählt ist
    if let Some(c) = figs.cell.filter(|_| figs.clip.is_empty()) {
        return draw(c, Color32::WHITE);
    }
    let clip = s.clips.get(figs.run.play.clip);
    if figs.ghost
        && let Some(c) = clip.filter(|c| c.frames.len() > 1)
    {
        let now = figs.run.play.frame.min(c.frames.len() - 1);
        let old = now.checked_sub(1).or((!c.once).then_some(c.frames.len() - 1));
        old.into_iter().for_each(|i| draw(c.frames[i].0, Color32::from_white_alpha(80)));
    }
    draw(figs.run.play.cell(&s.clips), Color32::WHITE);
    if let Some(n) = s.nine.filter(|_| figs.pick.is_none()) {
        let [l, t, r, b] = n.map(|n| n as f32);
        let (min, max) = (v.at(pos2(l, t)), v.at(pos2(s.size[0] - r, s.size[1] - b)));
        let line = Stroke::new(1.0, theme::LINK);
        for q in [min, max] {
            g.vline(q.x, whole.y_range(), line);
            g.hline(whole.x_range(), q.y, line);
        }
    }
}
/// Der Fußpunkt lässt sich ziehen, auf ganze Punkte, mit Alt auch dazwischen
fn foot(ui: &Ui, cx: &mut Cx, doc: &Doc, s: &Sheet, v: &Screen, g: &Painter) {
    let [x, y] = doc.desc.foot.unwrap_or(s.foot);
    let q = v.at(pos2(x, y));
    let r = ui.interact(Rect::from_center_size(q, vec2(18.0, 18.0)), ui.scope_id().with("foot"), Sense::drag());
    r.named(egui::Role::GraphicsSymbol, "Foot").holds(&format!("{x}, {y}"));
    let ink = if r.hovered() || r.dragged() { theme::BRIGHT } else { theme::ACCENT };
    g.circle_stroke(q, 5.0, Stroke::new(3.5, theme::shade(150)));
    g.circle_stroke(q, 5.0, Stroke::new(1.6, ink));
    g.circle_filled(q, 1.5, ink);
    if let Some(m) = r.interact_pointer_pos().filter(|_| r.dragged()) {
        let (p, k) = (v.back(m), if ui.input(|i| i.modifiers.alt) { 10.0 } else { 1.0 });
        let to = [p.x, p.y].map(|c| (c * k).round() / k);
        if to != [x, y] {
            let to = to.map(|c| tidy(c as f64));
            cx.ed.step(ui.ctx(), "Move the foot", |p| p.set(doc.root, "foot", json!(to)));
        }
    }
    r.on_hover_text(format!("The point that stands at the place of the thing: {x}, {y}"));
}
/// Zurück zur Bewegung, wenn daneben geklickt wird
pub fn back(cx: &mut Cx, doc: &Doc) {
    let figs = &mut cx.ed.flat.figs;
    figs.pick = doc.moving(&figs.clip).map(|p| (p.sort, p.name.clone()));
}
/// Ein Stück der Datei wählen. Eine Bewegung läuft dann auch
pub fn choose(cx: &mut Cx, sort: Sort, name: &str) {
    let figs = &mut cx.ed.flat.figs;
    figs.pick = Some((sort, name.into()));
    if sort.moves() && figs.clip != name {
        (figs.clip, figs.frame, figs.cell) = (name.into(), None, None);
    }
}
