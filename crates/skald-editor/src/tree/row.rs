//! Eine Zeile im Baum zeichnen und sagen, was mit ihr geschehen soll.
use super::{
    Dragged, actions,
    model::{Node, What},
};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, ROW, icons},
};
use egui::{Align2, Color32, DragAndDrop, FontId, Rect, Sense, Stroke, Ui, pos2, vec2};
use skald_edit::{Kind, ThingId};

#[derive(Clone)]
pub enum Act {
    Fold,
    Click,
    Focus,
    /// Diese Dinge sollen hierher
    Drop(Vec<ThingId>),
}
const MENU: &[&str] = &[
    "view.focus",
    "-",
    "edit.cut",
    "edit.copy",
    "edit.paste",
    "edit.twice",
    "edit.delete",
    "-",
    "edit.rename",
    "edit.group",
    "edit.prefab",
    "edit.unpack",
    "prefab.open",
    "find.name",
    "-",
    "edit.hide",
    "edit.isolate",
    "edit.lock",
];

pub fn ui(ui: &mut Ui, cx: &mut Cx, n: &Node, k: usize) -> Option<Act> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
    let item = n.item();
    let on = item.is_some_and(|i| cx.ed.select.has(i));
    resp.named(egui::Role::Row, &n.title).on(on).level(n.depth.into());
    if !n.more.is_empty() {
        resp.holds(&n.more);
    }
    if let Some(open) = n.open {
        resp.unfolds(open);
    }
    let mut act = None;
    let left = r.left() + 6.0 + n.depth as f32 * 14.0;
    let g = ui.painter();
    let over = resp.hovered() || item.is_some() && cx.ed.select.hover == item;
    let fill = match (on, over) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ if k % 2 == 1 => theme::STRIPE,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, fill);
    if item.is_some() && cx.ed.select.primary() == item {
        g.rect_filled(r.with_max_x(r.left() + 2.0), 0.0, theme::ACCENT);
    }
    for d in 0..n.depth {
        let x = r.left() + 13.0 + d as f32 * 14.0;
        g.vline(x, r.y_range(), Stroke::new(1.0, theme::LINE));
    }
    if let Some(open) = n.open {
        let c = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
        g.text(pos2(left + 7.0, r.center().y), Align2::CENTER_CENTER, c, FontId::proportional(10.5), theme::WEAK);
    }
    let foreign = item.is_some_and(|i| cx.ed.review.has(i.thing) || cx.ed.sync.foreign.contains_key(&i.thing));
    let gone = item.is_some_and(|i| cx.ed.select.hidden.contains(&i.thing));
    let ink = match (gone, foreign, on) {
        (true, ..) => theme::FAINT,
        (_, true, _) => theme::AGENT,
        (_, _, true) => theme::BRIGHT,
        _ => theme::TEXT,
    };
    let tint = n.tint.filter(|_| !gone).unwrap_or(if on || foreign { ink } else { theme::WEAK });
    g.text(pos2(left + 23.0, r.center().y), Align2::CENTER_CENTER, n.icon, FontId::proportional(14.5), tint);
    let room = r.right() - left - 36.0 - 52.0;
    let title = g.layout_no_wrap(n.title.clone(), FontId::proportional(12.5), ink);
    let w = title.size().x.min(room);
    let clip = Rect::from_min_size(pos2(left + 36.0, r.top()), vec2(room, ROW));
    let c = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
    c.galley(pos2(left + 36.0, r.center().y - title.size().y / 2.0), title, ink);
    c.text(
        pos2(left + 36.0 + w + 8.0, r.center().y),
        Align2::LEFT_CENTER,
        &n.more,
        FontId::proportional(11.0),
        theme::FAINT,
    );
    let mut side = false;
    let near = resp.contains_pointer() && !DragAndDrop::has_any_payload(ui.ctx());
    if let Some(i) =
        item.filter(|i| i.row.is_none() && cx.ed.docs.p.sort(i.thing).is_some_and(|x| matches!(x.kind, Kind::Thing(_))))
    {
        side |= switch(ui, cx, i.thing, r, 0, near, &n.title);
        side |= switch(ui, cx, i.thing, r, 1, near, &n.title);
    }
    if let Some(i) = item.filter(|_| resp.hovered()) {
        cx.ed.select.hover = Some(i);
    }
    let caret = Rect::from_min_size(pos2(left, r.top()), vec2(15.0, ROW));
    if resp.clicked() && !side {
        let on_caret = resp.interact_pointer_pos().is_some_and(|p| caret.contains(p)) && n.open.is_some();
        act = Some(if on_caret { Act::Fold } else { Act::Click });
    }
    if resp.double_clicked() && !side {
        act = Some(if n.what == What::Folder { Act::Fold } else { Act::Focus });
    }
    if resp.secondary_clicked()
        && let Some(i) = item.filter(|i| !cx.ed.select.has(*i))
    {
        cx.ed.select.only(i);
    }
    if item.is_some() {
        resp.context_menu(|ui| actions(ui, cx, MENU));
    }
    drag(ui, cx, n, &resp, r).or(act)
}
fn drag(ui: &Ui, cx: &Cx, n: &Node, resp: &egui::Response, r: Rect) -> Option<Act> {
    if resp.drag_started()
        && let Some(i) = n.item()
    {
        let all = if cx.ed.select.has(i) { cx.ed.select.things() } else { vec![i.thing] };
        let whole = |t: &ThingId| cx.ed.docs.p.sort(*t).is_some_and(|i| matches!(i.kind, Kind::Thing(_)));
        DragAndDrop::set_payload(ui.ctx(), Dragged(all.into_iter().filter(whole).collect()));
    }
    if resp.dragged()
        && let (Some(p), Some(d)) = (ui.ctx().pointer_latest_pos(), DragAndDrop::payload::<Dragged>(ui.ctx()))
    {
        let text = crate::edits::count(d.0.len());
        let g = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("drag")));
        crate::viewport::label(&g, p + vec2(14.0, 10.0), &text);
    }
    if DragAndDrop::has_payload_of_type::<Dragged>(ui.ctx()) && ui.rect_contains_pointer(r) {
        let line = Stroke::new(1.5, theme::ACCENT);
        match n.what {
            What::Folder => drop(ui.painter().rect_stroke(r.shrink(1.0), 4.0, line, egui::StrokeKind::Inside)),
            What::Thing(..) => drop(ui.painter().hline(r.x_range(), r.bottom(), line)),
        }
        if ui.input(|i| i.pointer.any_released()) {
            return DragAndDrop::take_payload::<Dragged>(ui.ctx()).map(|d| Act::Drop(d.0.clone()));
        }
    }
    None
}
/// Auge (0) und Schloss (1) am rechten Rand. Rückgabe: angeklickt
fn switch(ui: &mut Ui, cx: &mut Cx, t: ThingId, r: Rect, k: usize, over: bool, title: &str) -> bool {
    let s = &mut cx.ed.select;
    let set = if k == 0 { &mut s.hidden } else { &mut s.locked };
    let on = set.contains(&t);
    if !on && !over {
        return false;
    }
    let at = Rect::from_center_size(pos2(r.right() - 18.0 - 20.0 * (1 - k) as f32, r.center().y), vec2(18.0, ROW));
    let hit = ui.interact(at, ui.scope_id().with((t, k)), Sense::click());
    hit.named(egui::Role::Button, &format!("{} {title}", ["Hide", "Lock"][k])).on(on);
    let hot = hit.contains_pointer();
    let icon = [[icons::EYE, icons::EYE_SLASH], [icons::LOCK_SIMPLE_OPEN, icons::LOCK_SIMPLE]][k][on as usize];
    let c = if hot {
        theme::BRIGHT
    } else if on {
        theme::ACCENT
    } else {
        theme::FAINT
    };
    ui.painter().text(at.center(), Align2::CENTER_CENTER, icon, FontId::proportional(13.0), c);
    if hit.clicked() {
        if on {
            set.remove(&t)
        } else {
            set.insert(t)
        };
        return true;
    }
    false
}
