//! Das Bild eines Satzes: Raster, wozu jede Stelle gehört, was fest ist. Ein Klick wählt die Kachel, die dort steht.
use super::{
    firm,
    read::{Role, Set, blocks},
};
use crate::named::Named;
use crate::{
    editor::Cx,
    flat2d::Art,
    theme::{self, icons},
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use skald_edit::json;

/// Schmalere Felder bekommen kein Raster
const FINE: f32 = 7.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Set, art: &Art) {
    let area = ui.available_rect_before_wrap();
    let r = ui.interact(area, ui.scope_id().with("sheet"), Sense::click_and_drag());
    r.named(egui::Role::Canvas, "Tiles");
    let all = Rect::from_min_size(Pos2::ZERO, art.size);
    let v = cx.ed.flat.sets.view.run(ui, &r, all);
    let g = ui.painter_at(area);
    g.rect_filled(area, 0.0, theme::WELL);
    g.rect_filled(v.rect(all), 0.0, Color32::from_white_alpha(9));
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    g.image(art.tex.id(), v.rect(all), whole, Color32::WHITE);
    let [columns, rows] = s.count(art.size);
    let place = |at: [u32; 2]| v.rect(s.rect([at[0], at[1], 1, 1]));
    if s.desc.size[0] as f32 * v.zoom >= FINE {
        let line = Stroke::new(1.0, Color32::from_white_alpha(20));
        let shown = v.rect(all);
        for q in (0..columns).map(|x| place([x, 0])) {
            g.vline(q.left(), shown.y_range(), line);
            g.vline(q.right(), shown.y_range(), line);
        }
        for q in (0..rows).map(|y| place([0, y])) {
            g.hline(shown.x_range(), q.top(), line);
            g.hline(shown.x_range(), q.bottom(), line);
        }
    }
    let (now, hex) = (cx.ed.flat.sets.tile.clone(), s.hex());
    for t in &s.tiles {
        for (role, b) in blocks(&t.d, hex) {
            let own = matches!(role, Role::Own | Role::Other);
            if own && !cx.ed.flat.sets.bare {
                let cells = (b[1]..b[1] + b[3]).flat_map(|y| (b[0]..b[0] + b[2]).map(move |x| [x, y]));
                cells.for_each(|c| firm::draw(&g, s, &t.d, place(c), false));
            }
            if role == Role::Own && t.name != now {
                g.rect_stroke(v.rect(s.rect(b)), 1.0, Stroke::new(1.0, theme::shade(150)), StrokeKind::Outside);
                g.rect_stroke(v.rect(s.rect(b)), 1.0, Stroke::new(1.0, theme::WEAK), StrokeKind::Inside);
            }
        }
    }
    if let Some(t) = s.find(&now) {
        blocks(&t.d, hex).into_iter().for_each(|(role, b)| mark(&g, v.rect(s.rect(b)), role));
    }
    let over = r.hover_pos().and_then(|m| s.place(v.back(m), art.size));
    if let Some(at) = over {
        g.rect_filled(place(at), 0.0, Color32::from_white_alpha(28));
    }
    if let Some(at) = cx.ed.flat.sets.cell.filter(|c| c[0] < columns && c[1] < rows) {
        g.rect_stroke(place(at), 0.0, Stroke::new(1.5, theme::BRIGHT), StrokeKind::Inside);
    }
    act(&r, cx, s, over);
    let Some(at) = over else { return };
    let who: Vec<String> = s.users(at).iter().map(|(t, role)| format!("{} {}", t.name, role.title())).collect();
    let who = if who.is_empty() { "nothing yet".into() } else { who.join(", ") };
    r.on_hover_text_at_pointer(format!("Column {}, row {}: {who}", at[0], at[1]));
}
/// Rahmen um ein Stück der gewählten Kachel
fn mark(g: &Painter, r: Rect, role: Role) {
    let ink = match role {
        Role::Own => theme::ACCENT,
        Role::Fill => theme::GOOD,
        Role::Deco => theme::CODE,
        _ => theme::LINK,
    };
    g.rect_stroke(r, 1.0, Stroke::new(3.5, theme::shade(140)), StrokeKind::Middle);
    g.rect_stroke(r, 1.0, Stroke::new(1.7, ink), StrokeKind::Middle);
    if !role.title().is_empty() && r.width() > 26.0 {
        let t = g.layout_no_wrap(role.title().into(), FontId::proportional(10.0), ink);
        let back = Align2::LEFT_TOP.anchor_size(r.left_top() + vec2(2.0, 2.0), t.size() + vec2(4.0, 0.0));
        g.rect_filled(back, 2.0, theme::shade(190));
        g.galley(back.min + vec2(2.0, 0.0), t, ink);
    }
}
fn act(r: &Response, cx: &mut Cx, s: &Set, over: Option<[u32; 2]>) {
    let sets = &mut cx.ed.flat.sets;
    if r.clicked() || r.secondary_clicked() {
        sets.cell = over;
    }
    if let Some(at) = over.filter(|_| r.clicked()) {
        let users = s.users(at);
        let now = users.iter().position(|u| u.0.name == sets.tile);
        if sets.copy {
            let to = users.first().map(|u| u.0).filter(|t| t.name != sets.tile);
            if let (Some(from), Some(to)) = (s.find(&sets.tile), to) {
                firm::copy(cx, from, to);
            }
        } else if let Some(t) = users.get(now.map_or(0, |i| (i + 1) % users.len())) {
            // Benutzen mehrere diese Stelle, kommt bei jedem Klick die nächste
            sets.tile = t.0.name.clone();
        }
    }
    if r.double_clicked() && over.is_some_and(|at| s.users(at).is_empty()) {
        cx.ed.run("tileset.tile");
    }
    r.context_menu(|ui| menu(ui, cx, s));
}
fn menu(ui: &mut Ui, cx: &mut Cx, s: &Set) {
    let Some(at) = cx.ed.flat.sets.cell else {
        ui.weak("Click a place inside the picture");
        return;
    };
    ui.set_min_width(200.0);
    if ui.button(format!("{}  New tile here …", icons::PLUS)).clicked() {
        cx.ed.run("tileset.tile");
        ui.close();
    }
    let Some(t) = s.find(&cx.ed.flat.sets.tile) else { return };
    ui.separator();
    if ui.button(format!("{} starts here", t.name)).clicked() {
        cx.ed.edit(&format!("Move {}", t.name), |p| p.set(t.id, &t.path("at"), json!(at)));
        ui.close();
    }
    let plain = t.d.auto == Default::default();
    if plain && ui.button(format!("One more picture for {}", t.name)).on_hover_text("One of them, by chance").clicked()
    {
        cx.ed.edit(&format!("Picture for {}", t.name), |p| match t.d.or.len() {
            0 => p.set(t.id, &t.path("or"), json!([at])),
            n => p.insert_item(t.id, &t.path("or"), n, json!(at)),
        });
        ui.close();
    }
    let tip = "Where only tiles of the same kind are around";
    if ui.button(format!("Inside of {} starts here", t.name)).on_hover_text(tip).clicked() {
        cx.ed.edit(&format!("Inside of {}", t.name), |p| match t.d.fill {
            None => p.set(t.id, &t.path("fill"), json!({ "at": at })),
            Some(_) => p.set(t.id, &t.path("fill.at"), json!(at)),
        });
        ui.close();
    }
    if t.d.fill.is_some() && ui.button(format!("{} has no inside of its own", t.name)).clicked() {
        cx.ed.edit(&format!("Inside of {}", t.name), |p| p.unset(t.id, &t.path("fill")));
        ui.close();
    }
}
