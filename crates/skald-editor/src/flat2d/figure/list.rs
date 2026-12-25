//! Links: der ganze Bogen, seine Bewegungen und die Knochen und Teile einer Figur.
use super::{
    read::{Doc, Sort},
    stage,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    fuzzy,
    theme::{self, icons, widgets},
};
use egui::{Color32, FontId, RichText, ScrollArea, Sense, Ui, pos2, vec2};
use skald_core::scene::flat2d::{
    Sheet,
    puppet::{Puppet, Reach},
};

struct Line {
    sort: Sort,
    name: String,
    /// So weit eingerückt, wie es Knochen über ihm gibt
    deep: usize,
    /// Kleines rechts: Dauer oder woran es hängt
    more: String,
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, s: &Sheet) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(5.0);
        ui.set_width(150.0);
        widgets::search(ui, &mut cx.ed.flat.figs.find, "Search");
    });
    let q = cx.ed.flat.figs.find.clone();
    ScrollArea::vertical().auto_shrink(false).id_salt("list").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (none, whole) = (cx.ed.flat.figs.pick.is_none(), ("The whole sheet", icons::IMAGE));
        if line(ui, whole, 0, "", none && cx.ed.flat.figs.clip.is_empty()) {
            let figs = &mut cx.ed.flat.figs;
            (figs.pick, figs.frame) = (None, None);
            figs.clip.clear();
        }
        let mut last = None;
        for l in lines(doc, s).iter().filter(|l| fuzzy::score(&q, &l.name).is_some()) {
            if last != Some(l.sort.moves()) && s.puppet.is_some() {
                let t = if l.sort.moves() { "Motions" } else { "Bones and parts" };
                ui.add_space(6.0);
                ui.label(RichText::new(format!("  {t}")).size(11.0).color(theme::FAINT));
            }
            last = Some(l.sort.moves());
            let figs = &cx.ed.flat.figs;
            let on = match &figs.pick {
                Some((sort, name)) => *sort == l.sort && *name == l.name,
                None => l.sort.moves() && figs.clip == l.name,
            };
            if line(ui, (&l.name, l.sort.icon()), l.deep, &l.more, on) {
                stage::choose(cx, l.sort, &l.name);
            }
        }
    });
}
fn line(ui: &mut Ui, (name, icon): (&str, &str), deep: usize, more: &str, on: bool) -> bool {
    let (r, a) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
    a.named(egui::Role::Row, name).on(on).level(deep);
    let back = match (on, a.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    let g = ui.painter_at(r);
    g.rect_filled(r, 0.0, back);
    let x = r.left() + 8.0 + (deep.min(6) * 9) as f32;
    let font = FontId::proportional(12.5);
    g.text(pos2(x, r.center().y), egui::Align2::LEFT_CENTER, icon, font, theme::FAINT);
    let end = g.text(
        r.right_center() - vec2(8.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        more,
        FontId::proportional(10.5),
        theme::FAINT,
    );
    let t = widgets::cut(ui, name, 12.0, theme::TEXT, end.left() - x - 24.0);
    g.galley(pos2(x + 19.0, r.center().y - t.size().y / 2.0), t, theme::TEXT);
    a.clicked()
}
/// Bewegungen, wie das Spiel sie kennt, auch Tags aus Aseprite. Jedes Teil unter seinem Knochen
fn lines(doc: &Doc, s: &Sheet) -> Vec<Line> {
    let sort = if s.puppet.is_some() { Sort::Motion } else { Sort::Clip };
    // `still` steht für ein Bild ohne Bewegung, der ganze Bogen zeigt es schon
    let real = |n: &str| doc.moving(n).is_some() || n != "still";
    let secs = |v: f32| format!("{v:.2} s");
    let moves = s.clips.iter().filter(|c| real(&c.name));
    let mut out: Vec<Line> = moves.map(|c| Line { sort, name: c.name.clone(), deep: 0, more: secs(c.len()) }).collect();
    let Some(p) = &s.puppet else { return out };
    (0..p.bones.len()).filter(|i| p.bones[*i].on.is_none()).for_each(|i| below(p, i, 0, &mut out));
    let reach = |r: &Reach| Line { sort: Sort::Reach, name: r.name.clone(), deep: 0, more: "reach".into() };
    out.extend(p.reaches.iter().map(reach));
    out
}
fn below(p: &Puppet, i: usize, deep: usize, out: &mut Vec<Line>) {
    let line = |sort, name: &str, deep, more: &str| Line { sort, name: name.into(), deep, more: more.into() };
    out.push(line(Sort::Bone, &p.bones[i].name, deep, ""));
    for q in p.parts.iter().filter(|q| q.bone == i) {
        out.push(line(Sort::Part, &q.name, deep + 1, if q.hidden { "hidden" } else { "" }));
    }
    for k in (0..p.bones.len()).filter(|k| p.bones[*k].on == Some(i)) {
        below(p, k, deep + 1, out);
    }
}
