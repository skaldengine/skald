use super::{
    aim::{self, Aim, Held},
    lines::Line,
    live, search,
};
use crate::{
    drag::Load,
    editor::Cx,
    edits::objects,
    inspector::objects::order,
    named::Named,
    theme::{self, ROW, icons},
    tree::{actions, words},
};
use egui::{Align2, Color32, DragAndDrop, FontId, Rect, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use skald_edit::{Item, Objects, json};

pub enum Act {
    Fold,
    Click,
    Focus,
    Put(Held, Aim),
}
struct Shown {
    title: String,
    more: String,
    icon: &'static str,
    tint: Option<Color32>,
    active: bool,
    works: bool,
    seen: bool,
    changed: bool,
    copy: bool,
}
const MENU: &[&str] = &[
    "view.focus",
    "make.child",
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

fn shown(cx: &Cx, all: &Objects, i: usize) -> Shown {
    let p = &cx.ed.docs.p;
    let values = p.object_values(all, i);
    let title = objects::title(all, i);
    let copy = all.prefab(i).is_some() && !all.is_root(i);
    let made = all.prefab(i).filter(|_| copy).or_else(|| search::made_of(&values));
    let more = made.filter(|m| *m != title).unwrap_or_default().to_string();
    let lamp = values.has("light") && !values.has("model") && !values.has("character");
    let color = values.get("light.color").or_else(|| p.default_of("light.color")).filter(|_| lamp);
    let line: Vec<usize> = std::iter::successors(Some(i), |i| all.parent(*i)).collect();
    let hidden = |i: &usize| p.object_item(all, *i).is_some_and(|item| cx.ed.select.is_hidden(item));
    Shown {
        more,
        icon: order::strongest(&values),
        tint: color.as_ref().and_then(crate::pose::vec3).map(words::bright),
        active: values.is_active(),
        works: line.iter().all(|i| p.object_values(all, *i).is_active()),
        seen: !line.iter().any(hidden),
        changed: p.differs(all, i) || all.is_added(i),
        copy,
        title,
    }
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, all: &Objects, i: usize, line: &Line, k: usize) -> Option<Act> {
    let item = cx.ed.docs.p.object_item(all, i)?;
    let row = shown(cx, all, i);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
    let on = cx.ed.select.has(item);
    resp.named(Role::Row, &row.title).on(on).level(line.depth.into());
    let state = if row.changed { format!("{} changed", row.more) } else { row.more.clone() };
    if !state.is_empty() {
        resp.holds(state.trim());
    }
    if let Some(open) = line.open {
        resp.unfolds(open);
    }
    let left = r.left() + 6.0 + line.depth as f32 * 14.0;
    let over = resp.contains_pointer() || cx.ed.select.hover == Some(item);
    back(ui, r, (on, over, cx.ed.select.primary() == Some(item)), k, line);
    let foreign = cx.ed.review.has(item.thing) || cx.ed.sync.foreign.contains_key(&item.thing);
    let asks = cx.ed.review.proposals.asks(item.thing).filter(|_| item.row.is_none());
    if let Some(by) = cx.ed.review.by(item.thing).next().or(asks) {
        resp.by(by);
    }
    let asks = asks.is_some();
    let ink = match (!row.works || !row.seen, all.is_lost(i), foreign, on) {
        (true, ..) => theme::FAINT,
        (_, true, ..) => theme::BAD,
        (_, _, true, _) => theme::AGENT,
        (.., true) => theme::BRIGHT,
        _ => theme::TEXT,
    };
    let g = ui.painter();
    let tint = row.tint.filter(|_| row.works && row.seen).unwrap_or(if on || foreign { ink } else { theme::WEAK });
    g.text(pos2(left + 23.0, r.center().y), Align2::CENTER_CENTER, row.icon, FontId::proportional(14.5), tint);
    let room = (r.right() - left - 36.0 - 72.0).max(10.0);
    let title = g.layout_no_wrap(row.title.clone(), FontId::proportional(12.5), ink);
    let w = title.size().x.min(room);
    let clip = Rect::from_min_size(pos2(left + 36.0, r.top()), vec2(room, ROW));
    let c = g.with_clip_rect(clip.intersect(ui.clip_rect()));
    c.galley(pos2(left + 36.0, r.center().y - title.size().y / 2.0), title, ink);
    let mut x = left + 36.0 + w + 8.0;
    if row.changed {
        c.circle_filled(pos2(x, r.center().y), 3.0, theme::ACCENT);
        x += 9.0;
    }
    if asks {
        c.circle_stroke(pos2(x, r.center().y), 3.0, Stroke::new(1.2, theme::AGENT));
        x += 9.0;
    }
    let more = if row.copy { format!("{} {}", icons::DIAMOND, row.more) } else { row.more };
    let ink = if row.copy { theme::ACCENT_DIM } else { theme::FAINT };
    c.text(pos2(x, r.center().y), Align2::LEFT_CENTER, more, FontId::proportional(11.0), ink);
    let near = resp.contains_pointer() && !DragAndDrop::has_any_payload(ui.ctx());
    if active(ui, r, item, &row.title, row.active, near || on) {
        cx.ed.act_on("object.set", &[item], json!({ "key": "active", "value": !row.active }));
    }
    if !all.is_root(i) {
        switch(ui, cx, item, r, 0, near, &row.title);
        switch(ui, cx, item, r, 1, near, &row.title);
    }
    if resp.hovered() {
        cx.ed.select.hover = Some(item);
    }
    if resp.secondary_clicked() && !on {
        cx.ed.select.only(item);
    }
    resp.context_menu(|ui| actions(ui, cx, MENU));
    let caret = r.with_min_x(left).with_max_x(left + 15.0);
    let on_caret = line.open.is_some() && resp.interact_pointer_pos().is_some_and(|p| caret.contains(p));
    let act = match (resp.double_clicked(), resp.clicked()) {
        (_, true) if on_caret => Some(Act::Fold),
        (true, _) => Some(Act::Focus),
        (_, true) => Some(Act::Click),
        _ => None,
    };
    if resp.drag_started() && !all.is_root(i) {
        let items = if on { cx.ed.select.items().to_vec() } else { vec![item] };
        DragAndDrop::set_payload(ui.ctx(), Load::Objects(objects::tops(&cx.ed.docs.p, &items)));
    }
    if resp.dragged() {
        label(ui);
    }
    dropped(ui, r, |held, at| aim::pick(held, item, all.is_root(i), r, at)).or(act)
}
pub fn dropped(ui: &Ui, r: Rect, pick: impl FnOnce(&Held, egui::Pos2) -> Option<Aim>) -> Option<Act> {
    let held = aim::held(ui.ctx())?;
    let at = ui.ctx().pointer_latest_pos().filter(|_| ui.rect_contains_pointer(r))?;
    let aim = pick(&held, at)?;
    let line = Stroke::new(1.5, theme::ACCENT);
    match aim {
        Aim::Child(_) => drop(ui.painter().rect_stroke(r.shrink(1.0), 4.0, line, StrokeKind::Inside)),
        Aim::Before(_) => drop(ui.painter().hline(r.x_range(), r.top() + 1.0, line)),
        Aim::After(_) => drop(ui.painter().hline(r.x_range(), r.bottom() - 1.0, line)),
        Aim::End => drop(ui.painter().hline(r.x_range(), r.top() + 1.0, line)),
    }
    if !ui.input(|i| i.pointer.any_released()) {
        return None;
    }
    DragAndDrop::clear_payload(ui.ctx());
    Some(Act::Put(held, aim))
}
fn label(ui: &Ui) {
    let (Some(at), Some(Held::Objects(all))) = (ui.ctx().pointer_latest_pos(), aim::held(ui.ctx())) else { return };
    let g = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("drag")));
    crate::viewport::label(&g, at + vec2(14.0, 10.0), &crate::edits::count(all.len()));
}
fn back(ui: &Ui, r: Rect, (on, over, first): (bool, bool, bool), k: usize, line: &Line) {
    let g = ui.painter();
    let fill = match (on, over) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ if k % 2 == 1 => theme::STRIPE,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, fill);
    if first {
        g.rect_filled(r.with_max_x(r.left() + 2.0), 0.0, theme::ACCENT);
    }
    for d in 0..line.depth {
        g.vline(r.left() + 13.0 + d as f32 * 14.0, r.y_range(), Stroke::new(1.0, theme::LINE));
    }
    if let Some(open) = line.open {
        let icon = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
        let at = pos2(r.left() + 13.0 + line.depth as f32 * 14.0, r.center().y);
        g.text(at, Align2::CENTER_CENTER, icon, FontId::proportional(10.5), theme::WEAK);
    }
}
fn button(ui: &Ui, r: Rect, item: Item, k: usize) -> egui::Response {
    let at = Rect::from_center_size(pos2(r.right() - 14.0 - 19.0 * k as f32, r.center().y), vec2(18.0, ROW));
    ui.interact(at, ui.scope_id().with((item.thing.0, item.row.map(|r| r.0), k)), Sense::click())
}
fn paint(ui: &Ui, hit: &egui::Response, icon: &str, strong: bool) {
    let ink = match (hit.contains_pointer(), strong) {
        (true, _) => theme::BRIGHT,
        (_, true) => theme::ACCENT,
        _ => theme::FAINT,
    };
    ui.painter().text(hit.rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(13.0), ink);
}
fn active(ui: &Ui, r: Rect, item: Item, title: &str, on: bool, near: bool) -> bool {
    if on && !near {
        return false;
    }
    let hit = button(ui, r, item, 0);
    hit.named(Role::CheckBox, &format!("{title} active")).on(on);
    paint(ui, &hit, if on { icons::CHECK_SQUARE } else { icons::SQUARE }, !on);
    hit.on_hover_text("Off: not drawn, no light, no sound, no script, with everything below").clicked()
}
fn switch(ui: &Ui, cx: &mut Cx, item: Item, r: Rect, k: usize, near: bool, title: &str) {
    let s = &mut cx.ed.select;
    let set = if k == 0 { &mut s.hidden } else { &mut s.locked };
    let on = set.contains(&item);
    if !on && !near {
        return;
    }
    let hit = button(ui, r, item, 2 - k);
    hit.named(Role::Button, &format!("{} {title}", ["Hide", "Lock"][k])).on(on);
    let icons = [[icons::EYE, icons::EYE_SLASH], [icons::LOCK_SIMPLE_OPEN, icons::LOCK_SIMPLE]];
    paint(ui, &hit, icons[k][on as usize], on);
    if hit.clicked() {
        if on {
            set.remove(&item)
        } else {
            set.insert(item)
        };
    }
}
pub fn made(ui: &mut Ui, line: &Line, k: usize) -> Option<Act> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.named(Role::Row, "Made by scripts").level(0);
    if let Some(open) = line.open {
        resp.unfolds(open);
    }
    back(ui, r, (false, resp.hovered(), false), k, line);
    let at = pos2(r.left() + 30.0, r.center().y);
    ui.painter().text(at, Align2::LEFT_CENTER, "Made by scripts", FontId::proportional(12.0), theme::WEAK);
    resp.on_hover_text("These are gone when the game stops").clicked().then_some(Act::Fold)
}
pub fn running(ui: &mut Ui, cx: &mut Cx, id: u32, line: &Line, k: usize) -> Option<Act> {
    let (title, icon) = live::read(cx, id, |e| (live::title(e), live::icon(e)))?;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.named(Role::Row, &title).level(line.depth.into());
    if let Some(open) = line.open {
        resp.unfolds(open);
    }
    back(ui, r, (false, resp.hovered(), false), k, line);
    let left = r.left() + 6.0 + line.depth as f32 * 14.0;
    let font = FontId::proportional(14.5);
    ui.painter().text(pos2(left + 23.0, r.center().y), Align2::CENTER_CENTER, icon, font, theme::FAINT);
    let font = egui::RichText::new(&title).italics().size(12.5).color(theme::WEAK);
    let text = egui::WidgetText::from(font).into_galley(ui, None, r.right() - left - 44.0, egui::TextStyle::Body);
    ui.painter().galley(pos2(left + 36.0, r.center().y - text.size().y / 2.0), text, theme::WEAK);
    resp.context_menu(|ui| {
        if ui.button("Keep in the scene").clicked() {
            live::keep(cx, id);
            ui.close();
        }
    });
    resp.clicked().then_some(Act::Fold)
}
