//! Die Kamera bewegen: fliegen, kreisen, schieben, zoomen.
use super::Side;
use crate::editor::Cx;
use egui::{Key, PointerButton, Response, Ui, vec2};
use glam::Vec3;

pub fn ui(ui: &Ui, cx: &mut Cx, r: &Response) {
    let ctx = ui.ctx();
    let (dt, alt, motion, wheel) = ctx.input(|i| {
        let m = i.pointer.motion().unwrap_or(i.pointer.delta());
        (i.stable_dt.min(0.1), i.modifiers.alt, m, i.smooth_scroll_delta().y)
    });
    // Alt am Griff kopiert, statt zu kreisen
    let alt = alt && !cx.ed.look.busy;
    glide(ctx, cx, dt);
    let down = |b| r.is_pointer_button_down_on() && ctx.input(|i| i.pointer.button_down(b));
    let (left, right, mid) =
        (down(PointerButton::Primary), down(PointerButton::Secondary), down(PointerButton::Middle));
    leave_film(cx, left && alt || right || mid || r.contains_pointer() && wheel != 0.0);
    let (l, p) = (&mut cx.ed.look, &mut cx.ed.prefs);
    let turn = vec2(-motion.x, if p.invert_y { motion.y } else { -motion.y }) * p.turn;
    let fly = right && !alt && l.side.is_none();
    if fly && !l.flying {
        l.goal = None;
    }
    l.flying = fly;
    if fly {
        l.cam.turn(turn.x, turn.y);
        if wheel != 0.0 {
            p.fly_speed = (p.fly_speed * (wheel * 0.006).exp()).clamp(0.2, 400.0);
        }
        l.cam.pos += wish(ctx, &l.cam) * p.fly_speed * dt;
        ctx.request_repaint();
        return;
    }
    if alt && left && l.side.is_none() {
        l.cam.orbit(turn.x * 1.6, turn.y * 1.6);
        l.goal = None;
    } else if mid || l.side.is_some() && right {
        let v = l.view();
        let k = 2.0 * v.dist * (v.fov.to_radians() * 0.5).tan() / r.rect.height().max(1.0);
        l.cam.pos += (v.right() * -motion.x + v.up() * motion.y) * k;
        l.goal = None;
    } else if alt && right {
        zoom(l, (motion.x + motion.y) * 0.006, None);
    }
    if r.contains_pointer() && wheel != 0.0 {
        let at = ctx.pointer_hover_pos().map(|p| l.world().ray(p).1);
        zoom(l, wheel * 0.0035, at);
    }
}
/// Wer sich bewegt, verlässt die Kamera der Zwischenszene und beginnt an ihrer Stelle
fn leave_film(cx: &mut Cx, moves: bool) {
    let l = &mut cx.ed.look;
    if let Some(f) = l.film.take_if(|_| moves || l.goal.is_some()) {
        if l.goal.is_none() {
            l.cam = f.cam;
        }
        l.own_view();
        (cx.ed.sequence.through, cx.ed.sequence.playing) = (false, false);
        // Die Figuren bleiben, wo sie in diesem Augenblick waren
        cx.ed.sequence.acts = true;
    }
}
/// Näher heran, `at`: Richtung zur Maus, auf die es zugeht
fn zoom(l: &mut super::Look, by: f32, at: Option<Vec3>) {
    l.goal = None;
    let k = (-by).exp();
    let step = l.cam.dist * (1.0 - k);
    if l.side.is_some() {
        // Der Drehpunkt bleibt, der Ausschnitt ändert sich
        let p = l.cam.pivot();
        l.cam.dist = (l.cam.dist * k).clamp(0.2, 5000.0);
        l.cam.pos = p - l.cam.forward() * l.cam.dist;
        return;
    }
    l.cam.pos += at.unwrap_or(l.cam.forward()) * step;
    // Nicht am Drehpunkt hängen bleiben
    l.cam.dist = (l.cam.dist * k).max(1.2);
}
fn wish(ctx: &egui::Context, c: &super::Cam) -> Vec3 {
    let (f, r) = (c.forward(), c.right());
    ctx.input(|i| {
        let on = |a: Key, b: Key| i.key_down(a) as i32 as f32 - i.key_down(b) as i32 as f32;
        let v = f * on(Key::W, Key::S) + r * on(Key::D, Key::A) + Vec3::Y * on(Key::E, Key::Q);
        v.normalize_or_zero() * if i.modifiers.shift { 4.0 } else { 1.0 }
    })
}
fn glide(ctx: &egui::Context, cx: &mut Cx, dt: f32) {
    let l = &mut cx.ed.look;
    if let Some(g) = l.goal {
        if l.cam.glide(&g, dt) {
            l.goal = None;
        }
        ctx.request_repaint();
    }
}
/// Kamera auf die Auswahl richten, ohne Auswahl auf das, was unter der Bildmitte liegt
pub fn focus(cx: &mut Cx) {
    let Some(l) = &cx.live else { return };
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let w = l.game.world.borrow();
    for i in cx.ed.select.items() {
        for e in cx.ed.docs.map.ids(*i).iter().filter_map(|id| w.get(*id)) {
            if let Some(c) = super::flat::corners(&w, e).filter(|_| w.is_flat()) {
                let c = c.map(|c| c.extend(0.0));
                (lo, hi) = c.iter().fold((lo, hi), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
                continue;
            }
            let (mid, r) = l.a.models.get(&e.model).map_or((e.pos, 0.5), |m| {
                (e.xform().transform_point3(m.center), m.radius * e.scale.abs().max_element())
            });
            (lo, hi) = (lo.min(mid - r), hi.max(mid + r));
        }
    }
    drop(w);
    if lo.x > hi.x {
        for p in cx.ed.select.items().iter().filter_map(|i| super::gizmo::world(cx, *i)) {
            let at = cx.ed.look.frame.out(p.pos);
            (lo, hi) = (lo.min(at - 1.0), hi.max(at + 1.0));
        }
    }
    if lo.x > hi.x {
        // Tabellen eines Landes sind kein Ding, haben aber Punkte
        let world = l.game.world.borrow();
        let w = crate::inside::View::new(&world, cx.ed);
        let dots = cx.ed.select.items().iter().flat_map(|i| super::dots::of(&w, &cx.ed.docs.p, *i, None));
        (lo, hi) = dots.fold((lo, hi), |(lo, hi), d| {
            let at = cx.ed.look.frame.out(d.at);
            (lo.min(at - 2.0), hi.max(at + 2.0))
        });
    }
    if lo.x <= hi.x {
        let mid = (lo + hi) * 0.5;
        let l = &mut cx.ed.look;
        l.goal = Some(l.cam.focus(mid, (hi - lo).length() * 0.5 / 3f32.sqrt()));
    }
}
/// Zur Ansicht von einer Seite wechseln oder zurück
pub fn side(l: &mut super::Look, s: Option<Side>) {
    // 2D hat nur eine Seite
    if !l.flat {
        l.side = if l.side == s { None } else { s };
    }
}
