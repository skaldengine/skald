//! Griffe zum Bewegen, Drehen und Vergrößern der Auswahl. Sie bleiben auf dem Bildschirm immer gleich groß.
mod drag;
mod draw;
mod hit;
mod names;
mod settle;
mod sheet;
mod sides;
mod snap;

pub use drag::Drag;
pub use names::ui as names;
pub use snap::{on_plane, step};

use super::{Pivot, Proj, Space, Tool};
use crate::{
    editor::Cx,
    pose::{self, Can, Pose},
};
use egui::Pos2;
use glam::{Quat, Vec3};
use skald_edit::Item;

/// Länge der Griffe in Punkten des Bildschirms
pub(super) const SIZE: f32 = 86.0;

/// Woran gezogen wird. Die Zahl ist die Achse
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handle {
    Move(usize),
    /// Ebene quer zu dieser Achse
    Plane(usize),
    /// Auf den Flächen unter der Maus entlang
    Surface,
    Turn(usize),
    /// Um die Blickrichtung
    Roll,
    Scale(usize),
    Grow,
    Edge([i8; 2]),
}

/// Wo die Griffe stehen und wie sie ausgerichtet sind
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub tool: Tool,
    pub at: Vec3,
    pub foot: Vec3,
    pub axes: Quat,
    pub own: bool,
    pub sheet: Option<sheet::Sheet>,
    pub can: Can,
    /// Meter je Griff
    pub size: f32,
    /// In 2D: nur in der Bildebene
    pub flat: bool,
}
impl Frame {
    pub fn axis(&self, i: usize) -> Vec3 {
        self.axes * Vec3::AXES[i]
    }
    /// Zwei Richtungen quer zur Achse `i`
    pub fn plane(&self, i: usize) -> (Vec3, Vec3) {
        (self.axis((i + 1) % 3), self.axis((i + 2) % 3))
    }
    /// Zeigt die Achse fast genau auf das Auge? Dann lässt sich an ihr nicht ziehen
    pub fn faces(&self, p: &Proj, i: usize) -> bool {
        (self.at - p.cam.pos).normalize_or_zero().dot(self.axis(i)).abs() > 0.985
    }
    /// Achsen, um die sich drehen lässt
    pub fn turns(&self) -> std::ops::Range<usize> {
        if self.flat { 2..3 } else { 0..3 }
    }
    /// Winkel eines Kreises, der dem Auge zugewandt ist
    pub fn arc(&self, p: &Proj, i: usize) -> (Vec3, Vec3) {
        let (n, eye) = (self.axis(i), p.cam.pos - self.at);
        let u = (eye - n * eye.dot(n)).normalize_or(self.plane(i).0);
        (u, n.cross(u))
    }
}

/// Lage eines Dings: auf dem Boden, wenn es ab dort zählt. In einem offenen Prefab in dessen Achsen
pub fn world(cx: &Cx, i: Item) -> Option<Pose> {
    let mut p = pose::get(&cx.ed.docs.p, i)?;
    if p.ground
        && let Some(l) = &cx.live
    {
        p.pos.y += cx.ed.look.frame.rise(&l.game.world.borrow(), p.pos.x, p.pos.z);
        p.ground = false;
    }
    Some(p)
}
/// Griffe zur Auswahl, `None`: kein Werkzeug oder nichts, was sich bewegen lässt
pub fn frame(cx: &Cx, p: &Proj) -> Option<Frame> {
    let l = &cx.ed.look;
    if !matches!(l.tool, Tool::Move | Tool::Rotate | Tool::Scale | Tool::Rect | Tool::All) {
        return None;
    }
    let (docs, sel) = (&cx.ed.docs.p, &cx.ed.select);
    let locked = |i: &&Item| !sel.locked.contains(&i.thing);
    let last = sel.items().iter().rev().filter(locked).find_map(|i| Some((world(cx, *i)?, *i)))?;
    let mut can = Can { turn: false, scale: false };
    for c in sel.items().iter().filter_map(|i| pose::can(docs, *i)) {
        can = Can { turn: can.turn || c.turn, scale: can.scale || c.scale };
    }
    // Mehrere drehen sich um das zuletzt gewählte. Größe gilt immer in den eigenen Achsen
    let local = l.space == Space::Local || matches!(l.tool, Tool::Scale | Tool::Rect);
    let (foot, turn) = (last.0.pos, last.0.rot);
    let axes = if local { turn } else { Quat::IDENTITY };
    let own = axes.abs_diff_eq(turn, 1e-4);
    let at = if l.pivot == Pivot::Centre && l.tool != Tool::Rect { centre(cx).unwrap_or(foot) } else { foot };
    let items: Vec<Item> = sel.items().iter().filter(locked).copied().collect();
    let sheet = (l.tool == Tool::Rect).then(|| sheet::Sheet::of(cx, &items, p, at, axes, l.flat)).flatten();
    Some(Frame { tool: l.tool, at, foot, axes, own, sheet, can, size: p.metre(at) * SIZE, flat: l.flat })
}
fn centre(cx: &Cx) -> Option<Vec3> {
    let l = cx.live.as_ref()?;
    let (w, f) = (l.game.world.borrow(), &cx.ed.look.frame);
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let ids = cx.ed.select.items().iter().flat_map(|i| cx.ed.docs.map.ids(*i));
    for e in ids.filter_map(|id| w.get(id)) {
        let mid = l.a.models.get(&e.model).map_or(e.pos, |m| e.xform().transform_point3(m.center));
        let r = l.a.models.get(&e.model).map_or(0.0, |m| m.radius * e.scale.abs().max_element() / f.scale);
        (lo, hi) = (lo.min(f.into_axes(mid) - r), hi.max(f.into_axes(mid) + r));
    }
    (lo.x <= hi.x).then_some((lo + hi) * 0.5)
}

/// Liegt hier einer der Griffe?
pub fn covers(p: &Proj, f: &Frame, at: Pos2) -> bool {
    hit::find(p, f, at).is_some()
}
/// Zeichnen und nachsehen, welcher Griff unter der Maus liegt
pub fn ui(painter: &egui::Painter, p: &Proj, f: &Frame, mouse: Option<Pos2>, held: Option<Handle>) -> Option<Handle> {
    let over = held.or_else(|| mouse.and_then(|m| hit::find(p, f, m)));
    draw::all(painter, p, f, over, held);
    over
}
