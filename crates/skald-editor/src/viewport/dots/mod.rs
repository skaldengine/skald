//! Punkte im Text, die man im Bild zieht: Enden eines Seils, Drehpunkt eines Gelenks, Räder, Lauf eines Flusses,
//! Ziel einer Lampe, Punkte einer Straße. Ziehen bewegt waagrecht, mit Umschalt senkrecht, mit V an Ecken. Alt
//! verlängert einen Weg.
mod beside;
mod find;
mod write;

pub use beside::{flat, get, turned};
pub use find::{across, middle, of};

use super::{
    Proj,
    gizmo::step,
    marks::Mark,
    surface,
    ways::{Rows, Ways},
};
use crate::{editor::Cx, inside::View, theme};
use egui::{Align2, FontId, Key, Painter, PointerButton, Pos2, Stroke, Ui};
use glam::{Affine3A, Vec3};
use skald_drive::track::Road;
use skald_edit::Item;
use std::sync::Arc;
use write::How;

/// Ein Punkt der Auswahl
#[derive(Clone, Debug)]
pub struct Dot {
    pub item: Item,
    /// `from`, `path.2`, `wheel.0.at`
    pub path: String,
    pub name: String,
    /// Seine Zahlen gelten in diesen Achsen
    pub axes: Affine3A,
    pub at: Vec3,
    /// Nur x und z, er liegt auf dem Boden
    flat: bool,
    /// Steht in einer Liste, die länger und kürzer werden darf
    list: bool,
    means: Means,
}
/// Was der Text an seiner Stelle sagt
#[derive(Clone, Debug)]
enum Means {
    /// Zahlen in Klammern
    Point,
    /// Eine Zeile in einem Text voller Zahlen
    Row(Rows, usize),
    /// Abstand von diesem Ort
    Reach(Vec3),
    /// Meter an der Strecke entlang
    Along(Arc<Road>),
}
const NEAR: f32 = 9.0;
/// Mehr als das wird zu einem Teppich aus Punkten
const MOST: usize = 160;

/// Ein Punkt, an dem gerade gezogen wird
struct Held {
    dot: Dot,
    /// Von hier aus zählt der Zug. Wechselt er zwischen waagrecht und senkrecht, beginnt er neu
    at: Vec3,
    last: Vec3,
    up: bool,
    /// Wo gegriffen wurde, gemessen am Punkt
    off: Vec3,
    how: How,
}
#[derive(Default)]
pub struct Dots {
    held: Option<Held>,
    /// Umrisse von Strecke und Land. Die Punkte an der Strecke brauchen ihre Straße
    pub ways: Ways,
}
impl Dots {
    pub fn busy(&self) -> bool {
        self.held.is_some()
    }
    /// Rückgabe: Die Maus gehört einem Punkt
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>, free: bool) -> bool {
        let all = self.all(cx);
        if self.pull(ui, g, cx, p, mouse) {
            all.iter().for_each(|d| draw(g, p, d, false));
            return true;
        }
        let near = |d: &Dot| Some(p.at(d.at)?.distance(mouse?)).filter(|f| *f < NEAR);
        let over = all.iter().filter_map(|d| Some((near(d)?, d))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        let over = over.filter(|_| free);
        all.iter().for_each(|d| draw(g, p, d, over.is_some_and(|o| (o.item, &o.path) == (d.item, &d.path))));
        let (Some(d), Some(m)) = (over, mouse) else { return false };
        let more = if d.list { "   Alt adds a point   Double click removes it" } else { "" };
        let up = if d.can_rise() { "   Shift up and down" } else { "" };
        cx.ed.look.hint = Some(format!("{}: drag it{up}   V to a corner{more}", d.name));
        let (press, alt) = ui.input(|i| (i.pointer.button_pressed(PointerButton::Primary), i.modifiers.alt));
        if press {
            let off = d.at - under(cx, p, m, d.at, false, d.flat).unwrap_or(d.at);
            cx.ed.docs.p.begin(&format!("Move {}", d.name.to_lowercase()));
            let how = How { new: alt && d.list, lift: false };
            self.held = Some(Held { dot: d.clone(), at: d.at, last: d.at, up: false, off, how });
            cx.ed.look.busy = true;
        }
        true
    }
    fn all(&self, cx: &Cx) -> Vec<Dot> {
        let Some(l) = &cx.live else { return vec![] };
        let (world, sel) = (l.game.world.borrow(), &cx.ed.select);
        let w = View::new(&world, cx.ed);
        let mine = sel.items().iter().rev().take(6).filter(|i| !sel.locked.contains(&i.thing));
        mine.flat_map(|i| of(&w, &cx.ed.docs.p, *i, self.ways.road())).collect()
    }
    pub fn marks(&self, cx: &Cx, p: &Proj) -> Vec<Mark> {
        let mark = |d: Dot| Some(Mark { name: d.name, at: p.at(d.at).filter(|a| p.rect.contains(*a))?, on: false });
        self.all(cx).into_iter().filter_map(mark).collect()
    }
    fn pull(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>) -> bool {
        let Some(h) = &mut self.held else { return false };
        let (up, esc, mods, corner) =
            ui.input(|i| (!i.pointer.primary_down(), i.key_pressed(Key::Escape), i.modifiers, i.key_down(Key::V)));
        // Der zweite Klick zählt erst beim Loslassen, da hält die Maus den Punkt schon
        let twice = !esc && ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary));
        cx.ed.look.busy = true;
        ui.ctx().request_repaint();
        if esc || up {
            let gone = self.held.take().map(|h| h.dot).filter(|d| twice && d.list);
            if esc || gone.is_some() {
                cx.ed.docs.p.cancel()
            } else {
                cx.ed.docs.p.commit()
            }
            if let Some(d) = gone {
                cx.ed.edit("Remove a point", |q| write::remove(q, &d));
            }
            return true;
        }
        let Some(m) = mouse else { return true };
        let from = h.dot.at;
        let up = mods.shift && h.dot.can_rise();
        // Auf dem Boden folgt der Punkt der Fläche unter der Maus, bis er eine eigene Höhe hat
        let low = h.dot.flat && !h.how.lift;
        if up != h.up {
            (h.up, h.at) = (up, h.last);
            h.off = h.at - under(cx, p, m, h.at, up, low).unwrap_or(h.at);
        }
        let Some(mut to) = under(cx, p, m, h.at, up, low).map(|q| q + h.off) else { return true };
        if corner && let Some(v) = surface::vertex(cx, p, m, |_| true, 40.0) {
            to = v;
        } else if cx.ed.prefs.snap != mods.command {
            let s = cx.ed.prefs.snap_move;
            to = if up { to.with_y(step(to.y, s)) } else { Vec3::new(step(to.x, s), to.y, step(to.z, s)) };
        }
        // Ein Zittern der Hand ist noch kein Zug
        if ui.input(|i| i.pointer.press_origin()).is_some_and(|o| o.distance(m) < 3.0) {
            return true;
        }
        h.last = to;
        h.how.lift |= up;
        let (d, how) = (h.dot.clone(), h.how);
        let label = format!("{} {}", if how.new { "Add after" } else { "Move" }, d.name.to_lowercase());
        cx.ed.docs.p.cancel();
        cx.ed.docs.p.begin(&label);
        let r = {
            let w = cx.live.as_ref().map(|l| l.game.world.borrow());
            let f = cx.ed.look.frame;
            let ground = |x: f32, z: f32| w.as_ref().map_or(0.0, |w| f.floor(w, x, z));
            write::write(&mut cx.ed.docs.p, &d, to, how, &ground)
        };
        if let Err(e) = r {
            log::error!("{e:#}");
        }
        let by = to - from;
        super::drop::label(g, m + egui::vec2(20.0, 20.0), &format!("{:+.2}  {:+.2}  {:+.2} m", by.x, by.y, by.z));
        true
    }
}
impl Dot {
    /// Hat er eine Höhe, die im Text stehen kann?
    fn can_rise(&self) -> bool {
        match &self.means {
            Means::Row(r, _) => r.tall(),
            _ => !self.flat,
        }
    }
}
/// Ort unter der Maus: auf dem Boden, wenn der Punkt dort liegt, sonst auf einer Ebene durch `at`
fn under(cx: &Cx, p: &Proj, m: Pos2, at: Vec3, up: bool, low: bool) -> Option<Vec3> {
    let soil = || {
        let (o, d) = p.ray(m);
        surface::soil(cx, o, d)
    };
    (low && !up).then(soil).flatten().or_else(|| plane(p, m, at, up))
}
/// Unter der Maus auf der waagrechten Ebene durch `at`, oder senkrecht darüber
fn plane(p: &Proj, m: Pos2, at: Vec3, up: bool) -> Option<Vec3> {
    let (o, d) = p.ray(m);
    let n = if up { (p.cam.pos - at).with_y(0.0).normalize_or(Vec3::Z) } else { Vec3::Y };
    let k = d.dot(n);
    let t = (at - o).dot(n) / k;
    // Fast entlang der Ebene liefe der Punkt bis an den Horizont
    (k.abs() > 0.02 && t > 0.0 && t < 3000.0).then(|| o + d * t).map(|q| if up { at.with_y(q.y) } else { q })
}
fn draw(g: &Painter, p: &Proj, d: &Dot, over: bool) {
    let Some(at) = p.at(d.at) else { return };
    let r = egui::Rect::from_center_size(at, egui::Vec2::splat(if over { 12.0 } else { 9.0 }));
    let fill = if over { theme::BRIGHT } else { theme::ACCENT };
    g.rect(r, 2.0, fill, Stroke::new(1.5, theme::WELL), egui::StrokeKind::Outside);
    if over {
        let job = g.layout_no_wrap(d.name.clone(), FontId::proportional(12.0), theme::BRIGHT);
        let b = Align2::LEFT_CENTER.anchor_size(at + egui::vec2(12.0, 0.0), job.size() + egui::vec2(10.0, 6.0));
        g.rect_filled(b, 4.0, theme::POPUP.gamma_multiply(0.92));
        g.galley(b.min + egui::vec2(5.0, 3.0), job, theme::BRIGHT);
    }
}
