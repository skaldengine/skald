//! An einem Griff ziehen: Die Dinge der Welt folgen sofort, der Text bekommt am Ende einen einzigen Schritt.
use super::{Frame, Handle, snap};
use crate::{
    editor::Cx,
    pose::{self, Change, Pose},
    viewport::{Proj, surface},
};
use egui::{Modifiers, Pos2};
use glam::{Quat, Vec3};
use skald_edit::Item;
use std::collections::HashSet;

pub struct Drag {
    pub handle: Handle,
    frame: Frame,
    /// Wo gegriffen wurde: Stelle in der Welt, Maß entlang des Griffs, Maus
    point: Vec3,
    value: f32,
    mouse: Pos2,
    /// Lage im Text vor dem Ziehen
    items: Vec<(Item, Pose)>,
    /// Lage in der Welt vor dem Ziehen
    ents: Vec<(u32, Pose)>,
    own: HashSet<u32>,
    /// Manches steht nicht als Ding in der Welt: Lichter, Dunst. Dafür ändert sich der Text schon beim Ziehen
    bare: bool,
    /// Gesamter Winkel, auch über mehrere Umdrehungen
    angle: f32,
    /// Eigene Ecke, die an fremden Ecken einrastet
    corner: Option<Vec3>,
    pub change: Change,
    /// Das Vorbild bleibt am Ende stehen, eine Kopie steht am neuen Ort
    copy: bool,
}
impl Drag {
    pub fn begin(cx: &mut Cx, p: &Proj, f: Frame, handle: Handle, mouse: Pos2, copy: bool) -> Option<Self> {
        let sel = &cx.ed.select;
        let movable = |i: &&Item| !sel.locked.contains(&i.thing);
        let items: Vec<(Item, Pose)> =
            sel.items().iter().filter(movable).filter_map(|i| Some((*i, pose::get(&cx.ed.docs.p, *i)?))).collect();
        let (mut ents, mut bare) = (vec![], false);
        {
            let w = cx.live.as_ref()?.game.world.borrow();
            for (i, _) in &items {
                // Ein Tuch rechnet in der Welt, es hängt sich an jeder Stelle neu auf
                let soft = cx.ed.docs.p.info(i.thing).is_some_and(|x| x.key == "cloth");
                let ids = if soft { vec![] } else { cx.ed.docs.map.ids(*i) };
                bare |= ids.is_empty();
                ents.extend(
                    ids.iter()
                        .filter_map(|id| w.get(*id))
                        .map(|e| (e.id, Pose { pos: e.pos, rot: e.rot, scale: e.scale, ground: false })),
                );
            }
        }
        let own: HashSet<u32> = ents.iter().map(|e| e.0).collect();
        let mut d = Self {
            handle,
            frame: f,
            point: f.at,
            value: 0.0,
            mouse,
            items,
            ents,
            own,
            bare,
            angle: 0.0,
            corner: None,
            change: Change::at(f.at, f.axes),
            copy,
        };
        (d.point, d.value) = d.measure(p, mouse)?;
        d.corner = surface::vertex(cx, p, mouse, |id| d.own.contains(&id), 60.0);
        cx.ed.docs.p.begin(&d.label(cx));
        Some(d)
    }
    fn label(&self, cx: &Cx) -> String {
        let verb = match self.handle {
            _ if self.copy => "Copy",
            Handle::Move(_) | Handle::Plane(_) | Handle::Surface => "Move",
            Handle::Turn(_) | Handle::Roll => "Rotate",
            Handle::Scale(_) | Handle::Grow => "Scale",
        };
        match &self.items[..] {
            [(i, _)] => format!("{verb} {}", cx.ed.docs.name(*i)),
            all => format!("{verb} {} things", all.len()),
        }
    }
    /// Stelle unter der Maus auf diesem Griff und ihr Maß: Meter, Winkel oder Verhältnis
    fn measure(&self, p: &Proj, m: Pos2) -> Option<(Vec3, f32)> {
        let f = &self.frame;
        let (o, d) = p.ray(m);
        let plane = |n: Vec3| {
            let k = d.dot(n);
            (k.abs() > 1e-4).then(|| o + d * ((f.at - o).dot(n) / k)).filter(|q| (*q - o).dot(d) > 0.0)
        };
        Some(match self.handle {
            Handle::Move(i) | Handle::Scale(i) => {
                let t = along(o, d, f.at, f.axis(i));
                (f.at + f.axis(i) * t, t)
            }
            Handle::Plane(i) => (plane(f.axis(i))?, 0.0),
            Handle::Surface => (f.at, 0.0),
            Handle::Turn(i) => {
                let n = f.axis(i);
                if d.dot(n).abs() < 0.17 {
                    // Fast von der Seite: Der Weg auf dem Bildschirm entlang des Kreises zählt
                    let (u, v) = f.arc(p, i);
                    let (a, b) = (p.at(f.at + u * f.size)?, p.at(f.at + u * f.size + v * f.size * 0.2)?);
                    return Some((f.at, (m - self.mouse).dot((b - a).normalized()) / super::SIZE));
                }
                let q = plane(n)? - f.at;
                let (u, v) = f.plane(i);
                (f.at + q, q.dot(v).atan2(q.dot(u)))
            }
            Handle::Roll => {
                let c = p.at(f.at)?;
                (f.at, -(m.y - c.y).atan2(m.x - c.x))
            }
            Handle::Grow => (f.at, ((m - self.mouse).x - (m - self.mouse).y) / 140.0),
        })
    }
    /// `mods`: Strg schaltet das Raster um, Umschalt lehnt an die Fläche an. `corner`: an Ecken einrasten
    pub fn go(&mut self, cx: &mut Cx, p: &Proj, m: Pos2, mods: Modifiers, corner: bool) {
        let prefs = &cx.ed.prefs;
        let (on, moves, turns, scales) =
            (prefs.snap != mods.command, prefs.snap_move, prefs.snap_turn.to_radians(), prefs.snap_scale);
        let snap = |v: f32, s: f32| if on { snap::step(v, s) } else { v };
        let Some((q, value)) = self.measure(p, m) else { return };
        let f = self.frame;
        let mut c = Change::at(f.at, f.axes);
        match self.handle {
            Handle::Surface => self.settle(cx, p, m, mods, &mut c, on.then_some(moves)),
            Handle::Move(_) | Handle::Plane(_) => {
                c.shift = q - self.point;
                if corner && let Some(to) = surface::vertex(cx, p, m, |id| !self.own.contains(&id), 40.0) {
                    let by = to - self.corner.unwrap_or(f.at);
                    c.shift = match self.handle {
                        Handle::Move(i) => f.axis(i) * by.dot(f.axis(i)),
                        Handle::Plane(i) => by - f.axis(i) * by.dot(f.axis(i)),
                        _ => by,
                    };
                } else if on {
                    c.shift = self.on_grid(c.shift, moves);
                }
            }
            Handle::Turn(i) => {
                self.wind(value);
                c.turn = Quat::from_axis_angle(f.axis(i), snap(self.angle, turns));
            }
            Handle::Roll => {
                self.wind(value);
                c.turn = Quat::from_axis_angle(-p.cam.forward(), snap(self.angle, turns));
            }
            Handle::Scale(i) => c.scale[i] = positive(snap(value / self.value.max(f.size * 0.05), scales), scales),
            Handle::Grow => c.scale = Vec3::splat(positive(snap(value.exp(), scales), scales)),
        }
        self.change = c;
        self.show(cx);
    }
    /// Winkel ohne Sprung bei 180 Grad weiterzählen
    fn wind(&mut self, now: f32) {
        use std::f32::consts::{PI, TAU};
        self.angle += (now - self.value + PI).rem_euclid(TAU) - PI;
        self.value = now;
    }
    /// In den Achsen der Welt gilt das Raster der Welt, sonst eins, das beim Ding beginnt
    fn on_grid(&self, by: Vec3, s: f32) -> Vec3 {
        let f = &self.frame;
        let own = f.axes.inverse() * by;
        let free = match self.handle {
            Handle::Move(i) => [i == 0, i == 1, i == 2],
            Handle::Plane(i) => [i != 0, i != 1, i != 2],
            _ => [true; 3],
        };
        let from = if f.axes.abs_diff_eq(Quat::IDENTITY, 1e-5) { f.at } else { Vec3::ZERO };
        f.axes * snap::grid(from, own, free, s)
    }
    /// Auf die Fläche unter der Maus stellen
    fn settle(&self, cx: &mut Cx, p: &Proj, m: Pos2, mods: Modifiers, c: &mut Change, grid: Option<f32>) {
        let (o, d) = p.ray(m);
        let Some(hit) = surface::ray(cx, o, d, &self.own) else { return };
        c.shift = hit.pos - self.frame.at;
        if let Some(s) = grid {
            if self.frame.flat {
                c.shift = snap::grid(self.frame.at, c.shift, [true, true, false], s);
                return;
            }
            // Nur in der Ebene rasten, die Höhe gibt die Fläche vor
            c.shift = snap::grid(self.frame.at, c.shift, [true, false, true], s).with_y(c.shift.y);
        }
        if mods.shift && !self.frame.flat {
            let up = self.items.last().map_or(Vec3::Y, |i| i.1.rot * Vec3::Y);
            c.turn = Quat::from_rotation_arc(up.normalize(), hit.normal);
        }
    }
    /// Welt und, wo nötig, Text dem Griff nachführen
    fn show(&self, cx: &mut Cx) {
        if let Some(l) = &cx.live {
            let mut w = l.game.world.borrow_mut();
            for (id, from) in &self.ents {
                if let Some(e) = w.get_mut(*id) {
                    let n = self.change.pose(from);
                    (e.pos, e.rot, e.scale) = (n.pos, n.rot, n.scale);
                    if let Some(c) = &mut e.char {
                        c.yaw = pose::degrees(n.rot, Vec3::ZERO).x;
                    }
                }
            }
            w.place_colliders();
        }
        if self.bare {
            cx.ed.docs.p.cancel();
            let label = self.label(cx);
            cx.ed.docs.p.begin(&label);
            self.write(cx);
        }
    }
    fn write(&self, cx: &mut Cx) {
        let Some(l) = &cx.live else { return };
        let w = l.game.world.borrow();
        for (i, from) in &self.items {
            if let Err(e) = pose::apply(&mut cx.ed.docs.p, *i, from, &self.change, &|x, z| w.ground(x, z)) {
                log::error!("{e:#}");
            }
        }
    }
    pub fn end(mut self, cx: &mut Cx, keep: bool) {
        let (made, none) = (self.change, Change::at(self.frame.at, self.frame.axes));
        if !keep || self.copy {
            self.change = none;
        }
        self.show(cx);
        cx.ed.docs.p.cancel();
        self.change = made;
        if keep && !self.change.is_none() {
            let label = self.label(cx);
            cx.ed.docs.p.begin(&label);
            if self.copy {
                self.twice(cx);
            }
            self.write(cx);
            cx.ed.docs.p.commit();
        }
    }
    /// Von jetzt an geht es um die Kopien
    fn twice(&mut self, cx: &mut Cx) {
        let old: Vec<Item> = self.items.iter().map(|i| i.0).collect();
        match cx.ed.docs.p.duplicate(&old) {
            Ok(new) => {
                self.items.iter_mut().zip(&new).for_each(|(i, n)| i.0 = *n);
                cx.ed.select.set(new);
            }
            Err(e) => log::error!("{e:#}"),
        }
    }
    /// Maß neben der Maus
    pub fn text(&self) -> String {
        let c = &self.change;
        match self.handle {
            Handle::Move(i) => format!("{}  {:+.2} m", ["X", "Y", "Z"][i], c.shift.dot(self.frame.axis(i))),
            Handle::Plane(_) | Handle::Surface => {
                format!("{:+.2}  {:+.2}  {:+.2} m", c.shift.x, c.shift.y, c.shift.z)
            }
            Handle::Turn(_) | Handle::Roll => {
                let (n, a) = c.turn.to_axis_angle();
                let sign = if let Handle::Turn(i) = self.handle { n.dot(self.frame.axis(i)).signum() } else { 1.0 };
                format!("{:+.1}°", a.to_degrees() * sign)
            }
            Handle::Scale(i) => format!("{}  ×{:.2}", ["X", "Y", "Z"][i], c.scale[i]),
            Handle::Grow => format!("×{:.2}", c.scale.x),
        }
    }
}
/// Nie auf null oder umgestülpt
fn positive(v: f32, s: f32) -> f32 {
    v.max(s.clamp(0.01, 0.1))
}
/// Stelle auf der Achse, die dem Sehstrahl am nächsten kommt
fn along(o: Vec3, d: Vec3, at: Vec3, axis: Vec3) -> f32 {
    let (b, r) = (d.dot(axis), at - o);
    let k = 1.0 - b * b;
    if k < 1e-5 { 0.0 } else { (b * d.dot(r) - axis.dot(r)) / k }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_nearest_point_on_an_axis() {
        let t = along(Vec3::new(2.0, 5.0, 0.0), Vec3::NEG_Y, Vec3::ZERO, Vec3::X);
        assert!((t - 2.0).abs() < 1e-5, "{t}");
        let t = along(Vec3::new(-3.0, 1.0, 9.0), Vec3::NEG_Z, Vec3::new(1.0, 0.0, 0.0), Vec3::X);
        assert!((t + 4.0).abs() < 1e-5, "{t}");
    }
}
