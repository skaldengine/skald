//! Griffe für das, was in 2D neben Ort, Drehung und Größe zählt: Seiten eines Körpers, Reichweite und Richtung einer
//! Lampe, Rand von Wasser und Leinwand, Enden eines Gelenks. In 3D gibt es dafür `viewport/dots/`.
mod find;
mod write;

use super::plane;
use crate::{
    editor::Cx,
    inside::View,
    theme,
    viewport::{Proj, drop::label, gizmo, marks::Mark, shapes::Wire},
};
use egui::{Align2, FontId, Key, Painter, PointerButton, Pos2, Rect, Stroke, StrokeKind, Ui, vec2};
use find::Found;
use glam::Vec2;
use skald_edit::Item;
use write::Sets;

/// So nah muss die Maus kommen
const NEAR: f32 = 9.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Grip {
    item: Item,
    name: &'static str,
    path: String,
    at: Vec2,
    sets: Sets,
}
struct Held {
    grip: Grip,
    /// Wo gegriffen wurde, gemessen am Griff
    off: Vec2,
}
#[derive(Default)]
pub struct Grips {
    held: Option<Held>,
}
impl Grips {
    pub fn busy(&self) -> bool {
        self.held.is_some()
    }
    /// Rückgabe: Die Maus gehört einem Griff. `free`: Sie darf einen greifen
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>, free: bool) -> bool {
        let Found { grips, lines } = found(cx);
        let line = Wire { g, p, stroke: Stroke::new(1.3, theme::LINK) };
        lines.into_iter().for_each(|l| line.path(l.into_iter().map(|v| v.extend(0.0))));
        let grips = free_of_handles(grips, cx, p);
        let at = |v: Vec2| p.at(v.extend(0.0));
        if self.pull(ui, g, cx, p, mouse) {
            grips.iter().for_each(|d| draw(g, at(d.at), d.name, false));
            return true;
        }
        let near = |d: &Grip| Some(at(d.at)?.distance(mouse?)).filter(|f| free && *f < NEAR);
        let over = grips.iter().filter_map(|d| Some((near(d)?, d))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        grips.iter().for_each(|d| draw(g, at(d.at), d.name, over == Some(d)));
        let (Some(d), Some(m)) = (over, mouse) else { return false };
        let more = if matches!(d.sets, Sets::Body { .. }) { "   Alt moves both sides" } else { "" };
        cx.ed.look.hint = Some(format!("{}: drag it   Ctrl switches the snapping{more}", d.name));
        if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
            cx.ed.docs.p.begin(&format!("Change {}", d.name.to_lowercase()));
            self.held = Some(Held { grip: d.clone(), off: d.at - plane(p, m) });
            cx.ed.look.busy = true;
        }
        true
    }
    pub fn marks(&self, cx: &Cx, p: &Proj) -> Vec<Mark> {
        let mark = |d: Grip| {
            let at = p.at(d.at.extend(0.0)).filter(|a| p.rect.contains(*a))?;
            Some(Mark { name: d.name.into(), at, on: false })
        };
        free_of_handles(found(cx).grips, cx, p).into_iter().filter_map(mark).collect()
    }
    fn pull(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>) -> bool {
        let Some(h) = &self.held else { return false };
        let (up, esc, mods) = ui.input(|i| (!i.pointer.primary_down(), i.key_pressed(Key::Escape), i.modifiers));
        cx.ed.look.busy = true;
        ui.ctx().request_repaint();
        if esc || up {
            self.held = None;
            if esc {
                cx.ed.docs.p.cancel()
            } else {
                cx.ed.docs.p.commit()
            }
            return true;
        }
        let Some(m) = mouse else { return true };
        // Ein Zittern der Hand ist noch kein Zug
        if ui.input(|i| i.pointer.press_origin()).is_some_and(|o| o.distance(m) < 3.0) {
            return true;
        }
        let mut to = plane(p, m) + h.off;
        let snap = if cx.ed.prefs.snap != mods.command { cx.ed.prefs.snap_move } else { 0.0 };
        if h.grip.sets.snaps() {
            to = Vec2::new(gizmo::step(to.x, snap), gizmo::step(to.y, snap));
        }
        // Immer vom Anfang aus, damit sich beim Ziehen nichts aufsummiert
        let q = &mut cx.ed.docs.p;
        q.cancel();
        q.begin(&format!("Change {}", h.grip.name.to_lowercase()));
        match h.grip.write(q, to, mods.alt, snap) {
            Ok(t) => label(g, m + vec2(20.0, 20.0), &t),
            Err(e) => log::error!("{e:#}"),
        }
        true
    }
}
/// Wo schon einer zum Verschieben liegt, gilt der. Mit dem Werkzeug zum Auswählen sind alle da
fn free_of_handles(mut grips: Vec<Grip>, cx: &Cx, p: &Proj) -> Vec<Grip> {
    let frame = gizmo::frame(cx, p);
    let free = |q: Pos2| frame.as_ref().is_none_or(|f| !gizmo::covers(p, f, q));
    grips.retain(|d| p.at(d.at.extend(0.0)).is_some_and(free));
    grips
}
fn found(cx: &Cx) -> Found {
    let Some(l) = &cx.live else { return Found::default() };
    let (world, sel) = (l.game.world.borrow(), &cx.ed.select);
    let w = View::new(&world, cx.ed);
    let mut all = Found::default();
    for i in sel.items().iter().rev().take(6).filter(|i| !sel.locked.contains(&i.thing)) {
        all.add(&w, &cx.ed.docs.p, *i);
    }
    all
}
fn draw(g: &Painter, at: Option<Pos2>, name: &str, over: bool) {
    let Some(at) = at else { return };
    let r = Rect::from_center_size(at, egui::Vec2::splat(if over { 12.0 } else { 8.0 }));
    let fill = if over { theme::BRIGHT } else { theme::ACCENT };
    g.rect(r, 2.0, fill, Stroke::new(1.5, theme::WELL), StrokeKind::Outside);
    if over {
        let job = g.layout_no_wrap(name.into(), FontId::proportional(12.0), theme::BRIGHT);
        let b = Align2::LEFT_CENTER.anchor_size(at + vec2(12.0, 0.0), job.size() + vec2(10.0, 6.0));
        g.rect_filled(b, 4.0, theme::POPUP.gamma_multiply(0.92));
        g.galley(b.min + vec2(5.0, 3.0), job, theme::BRIGHT);
    }
}
