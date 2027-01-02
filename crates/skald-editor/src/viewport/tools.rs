use super::{Tool, craft::Craft, dots::Dots, drop::Drop, flat::grips::Grips, gizmo, marks, shapes, signs::Signs};
use crate::{editor::Cx, theme::picture::ACCENT};
use egui::{Key, PointerButton, Pos2, Rect, Response, Stroke, StrokeKind, Ui};
use skald_render::Pick;

pub const HOVER: u32 = 1;
pub const CLICK: u32 = 2;
pub const MORE: u32 = 3;
pub const BOX: u32 = 4;
pub const BOX_MORE: u32 = 5;

#[derive(Default)]
pub struct Tools {
    signs: Signs,
    drag: Option<gizmo::Drag>,
    corner: Option<Pos2>,
    drop: Drop,
    craft: Craft,
    dots: Dots,
    grips: Grips,
    last: Option<Pos2>,
}
impl Tools {
    pub fn ui(&mut self, ui: &Ui, cx: &mut Cx, r: &Response) {
        let (ctx, p) = (ui.ctx(), cx.ed.look.proj());
        let pulls = self.dots.busy() || self.grips.busy();
        cx.ed.look.busy = self.drag.is_some() || self.corner.is_some() || pulls;
        cx.ed.look.hint = None;
        let g = ui.painter().with_clip_rect(r.rect);
        let mouse = ctx.pointer_latest_pos().filter(|m| r.rect.contains(*m) || self.drag.is_some() || pulls);
        let mods = ctx.input(|i| i.modifiers);
        self.signs.refresh(cx);
        self.dots.ways.refresh(cx);
        let dropping = self.drop.ui(ui, cx, &p, r);
        if cx.ed.look.flat && cx.ed.look.show.grid {
            super::flat::grid(&g, &p);
        }
        if cx.ed.look.flat && cx.ed.look.show.solid {
            super::flat::firm(&g, cx);
        }
        let as_if = cx.ed.shows_as_if();
        let icons = cx.ed.look.show.icons && !as_if;
        if cx.ed.look.show.outline && !as_if {
            shapes::draw(&g, cx, &p);
            self.dots.ways.draw(&g, &p);
        }
        if icons {
            self.signs.draw(&g, cx, &p);
            let world = cx.ed.look.world();
            crate::sequence::path::draw(&g, cx, &world);
        }
        if self.pull(ui, cx, &p, mouse) || dropping {
            if dropping {
                self.hover(cx, mouse);
            }
            return;
        }
        if cx.ed.look.tool == Tool::Hand && !mods.alt {
            return hand(ui, cx, r);
        }
        if self.craft.ui(ui, cx, &p, r) {
            return;
        }
        let covered = mouse.is_some_and(|m| cx.ed.look.over.iter().any(|o| o.contains(m)));
        let near = r.contains_pointer() && !covered && !cx.ed.look.flying;
        let free = near && !mods.alt;
        let (flat, open) = (cx.ed.look.flat, near && self.corner.is_none());
        let pulled = match flat {
            _ if as_if => false,
            true => self.grips.ui(ui, &g, cx, &p, mouse, open),
            false => self.dots.ui(ui, &g, cx, &p, mouse, open),
        };
        if pulled {
            cx.ed.select.hover = None;
            return;
        }
        let f = gizmo::frame(cx, &p);
        let over = f.and_then(|f| gizmo::ui(&g, &p, &f, mouse.filter(|_| near && self.corner.is_none()), None));
        let press = near && ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary));
        if let (Some(f), Some(h), Some(m), true) = (f, over, mouse, press) {
            self.drag = gizmo::Drag::begin(cx, &p, f, h, m, mods.alt);
            cx.ed.look.busy = self.drag.is_some();
            return;
        }
        if over.is_some() {
            cx.ed.select.hover = None;
            return;
        }
        if r.drag_started_by(PointerButton::Primary) && !mods.alt {
            self.corner = ctx.input(|i| i.pointer.press_origin());
        }
        if self.frame(ui, &g, cx, &p, mouse, r.rect) {
            return;
        }
        let more = mods.shift || mods.command;
        let on = cx.ed.select.hover;
        if free && !more && r.double_clicked() && crate::inside::twice(cx, on) {
            return;
        }
        if r.clicked()
            && !mods.alt
            && let Some(m) = r.interact_pointer_pos()
        {
            match self.signs.find(cx, &p, m).filter(|_| icons) {
                Some(i) => cx.ed.select.click(Some(i), more),
                None => ask(cx, if more { MORE } else { CLICK }, m, m),
            }
        } else if free {
            self.hover(cx, mouse);
        } else {
            cx.ed.select.hover = None;
        }
    }
    pub fn names(&self, ui: &mut Ui, cx: &Cx) {
        if !marks::heard(ui) || cx.ed.shows_as_if() {
            return;
        }
        let p = cx.ed.look.proj();
        if cx.ed.look.show.icons {
            marks::group(ui, "Symbols", &self.signs.marks(cx, &p));
        }
        let grips = if cx.ed.look.flat { self.grips.marks(cx, &p) } else { self.dots.marks(cx, &p) };
        marks::group(ui, "Grips", &grips);
    }
    fn hover(&mut self, cx: &mut Cx, mouse: Option<Pos2>) {
        let Some(m) = mouse.filter(|m| self.last != Some(*m)) else { return };
        self.last = mouse;
        let p = cx.ed.look.proj();
        match self.signs.find(cx, &p, m).filter(|_| cx.ed.look.show.icons && !cx.ed.shows_as_if()) {
            Some(i) => cx.ed.select.hover = Some(i),
            None if cx.ed.look.pick.is_none() => ask(cx, HOVER, m, m),
            None => {}
        }
    }
    fn pull(&mut self, ui: &Ui, cx: &mut Cx, p: &super::Proj, mouse: Option<Pos2>) -> bool {
        let Some(d) = &mut self.drag else { return false };
        let g = ui.painter().with_clip_rect(p.rect);
        let (up, esc, mods, v) =
            ui.input(|i| (!i.pointer.primary_down(), i.key_pressed(Key::Escape), i.modifiers, i.key_down(Key::V)));
        if let Some(m) = mouse {
            d.go(cx, p, m, mods, v);
            d.draw(&g, p, v);
            super::drop::label(&g, m + egui::vec2(20.0, 20.0), &d.text());
        }
        let f = gizmo::frame(cx, p);
        if let Some(f) = f.filter(|f| f.tool == Tool::Rect) {
            gizmo::ui(&g, p, &f, None, Some(d.handle));
        } else if let Some(f) = f {
            let at = d.change.point(d.change.pivot);
            gizmo::ui(&g, p, &gizmo::Frame { at, axes: d.change.turn * f.axes, ..f }, None, Some(d.handle));
        }
        if up || esc {
            self.drag.take().unwrap().end(cx, !esc);
        }
        ui.ctx().request_repaint();
        true
    }
    fn frame(
        &mut self,
        ui: &Ui,
        g: &egui::Painter,
        cx: &mut Cx,
        p: &super::Proj,
        mouse: Option<Pos2>,
        all: Rect,
    ) -> bool {
        let (Some(a), b) = (self.corner, mouse.or_else(|| ui.ctx().pointer_latest_pos())) else { return false };
        let b = b.unwrap_or(a).clamp(all.min, all.max);
        let r = Rect::from_two_pos(a, b);
        if ui.input(|i| i.pointer.primary_down()) {
            g.rect(r, 1.0, ACCENT.gamma_multiply(0.10), Stroke::new(1.2, ACCENT), StrokeKind::Inside);
            return true;
        }
        self.corner = None;
        let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        if !more {
            cx.ed.select.clear();
        }
        if cx.ed.look.show.icons {
            let signs: Vec<_> = self.signs.inside(p, r).collect();
            cx.ed.select.add(signs);
        }
        cx.ed.look.framed = Some(r);
        ask(cx, BOX_MORE, a, b);
        true
    }
}
fn hand(ui: &Ui, cx: &mut Cx, r: &Response) {
    let l = &mut cx.ed.look;
    let held = r.dragged_by(PointerButton::Primary);
    if held {
        let (v, by) = (l.view(), r.drag_delta());
        let k = 2.0 * v.dist * (v.fov.to_radians() * 0.5).tan() / r.rect.height().max(1.0);
        l.cam.pos += (v.right() * -by.x + v.up() * by.y) * k;
        l.goal = None;
        l.film = None;
    }
    if r.hovered() {
        ui.ctx().set_cursor_icon(if held { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }
    cx.ed.select.hover = None;
}
fn ask(cx: &mut Cx, tag: u32, a: Pos2, b: Pos2) {
    let l = &mut cx.ed.look;
    let k = l.size[0] as f32 / l.rect.width().max(1.0);
    let px = |p: Pos2| [(p.x - l.rect.left()) * k, (p.y - l.rect.top()) * k];
    l.pick = Some(Pick { tag, from: px(a), to: px(b) });
}
