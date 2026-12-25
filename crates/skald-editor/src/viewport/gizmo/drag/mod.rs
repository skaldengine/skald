//! An einem Griff ziehen: Die Dinge der Welt folgen sofort, der Text bekommt am Ende einen einzigen Schritt.
mod measure;

use super::{
    Frame, Handle,
    settle::settle,
    sheet,
    sides::{PULL, Sides},
    snap,
};
use crate::{
    editor::Cx,
    pose::{self, Change, Pose},
    theme,
    viewport::{Proj, surface},
};
use egui::{Modifiers, Painter, Pos2, Stroke};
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
    /// Lage der Dinge in der Welt vor dem Ziehen, in den Achsen, in denen gearbeitet wird
    ents: Vec<(u32, Pose)>,
    own: HashSet<u32>,
    /// Manches steht nicht als Ding in der Welt: Lichter, Dunst. Dafür ändert sich der Text schon beim Ziehen
    bare: bool,
    /// Gesamter Winkel, auch über mehrere Umdrehungen
    angle: f32,
    /// Eigene Ecke, die an fremden Ecken einrastet, und die fremde
    corner: Option<Vec3>,
    onto: Option<Vec3>,
    /// Nachbarn, an deren Seiten es einrastet
    sides: Option<Sides>,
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
                let soft = cx.ed.docs.p.sort(i.thing).is_some_and(|x| x.key == "cloth");
                let ids = if soft { vec![] } else { cx.ed.docs.map.ids(*i) };
                bare |= ids.is_empty();
                ents.extend(
                    ids.iter()
                        .filter_map(|id| w.get(*id))
                        .map(|e| (e.id, Pose { pos: e.pos, rot: e.rot, scale: e.scale, ground: false }))
                        .map(|(id, p)| (id, cx.ed.look.frame.pose_into(&p))),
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
            onto: None,
            sides: None,
            change: Change::at(f.at, f.axes),
            copy,
        };
        (d.point, d.value) = d.measure(p, mouse)?;
        d.corner = surface::vertex(cx, p, mouse, |id| d.own.contains(&id), 60.0);
        // Gedrehte Achsen haben mit den Seiten der Nachbarn nichts gemein
        if cx.ed.prefs.snap_sides && matches!(handle, Handle::Move(_) | Handle::Plane(_)) && d.straight() {
            let items: Vec<Item> = d.items.iter().map(|i| i.0).collect();
            d.sides = Sides::around(cx, &items, &d.own, copy);
        }
        cx.ed.docs.p.begin(&d.label(cx));
        Some(d)
    }
    fn label(&self, cx: &Cx) -> String {
        let verb = match self.handle {
            _ if self.copy => "Copy",
            Handle::Move(_) | Handle::Plane(_) | Handle::Surface => "Move",
            Handle::Turn(_) | Handle::Roll => "Rotate",
            Handle::Scale(_) | Handle::Grow | Handle::Edge(_) => "Scale",
        };
        match &self.items[..] {
            [(i, _)] => format!("{verb} {}", cx.ed.docs.name(*i)),
            all => format!("{verb} {} things", all.len()),
        }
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
            Handle::Surface => {
                let what = (&f, &self.items[..], &self.own);
                c = settle(cx, p, m, mods, what, on.then_some(moves)).unwrap_or(c);
            }
            Handle::Move(_) | Handle::Plane(_) => {
                c.shift = q - self.point;
                self.onto = None;
                self.sides.iter_mut().for_each(|s| s.clear());
                if corner && let Some(to) = surface::vertex(cx, p, m, |id| !self.own.contains(&id), 40.0) {
                    self.onto = Some(to);
                    let by = to - self.corner.unwrap_or(f.foot);
                    c.shift = match self.handle {
                        Handle::Move(i) => f.axis(i) * by.dot(f.axis(i)),
                        Handle::Plane(i) => by - f.axis(i) * by.dot(f.axis(i)),
                        _ => by,
                    };
                } else {
                    let raw = c.shift;
                    if on {
                        c.shift = self.on_grid(raw, moves);
                    }
                    let free = self.free();
                    if let Some(s) = self.sides.as_mut().filter(|_| !mods.command) {
                        let to = s.pull(raw, free, p.metre(q) * PULL);
                        c.shift = Vec3::from_array([0, 1, 2].map(|k| to[k].unwrap_or(c.shift[k])));
                        s.settle(c.shift);
                    }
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
            Handle::Edge(e) => {
                c = sheet::change(&f, e, q - self.point, mods.shift, |v| snap(v, moves)).unwrap_or(c);
            }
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
        let from = if self.straight() { f.foot } else { Vec3::ZERO };
        f.axes * snap::grid(from, own, self.free(), s)
    }
    fn straight(&self) -> bool {
        self.frame.axes.abs_diff_eq(Quat::IDENTITY, 1e-5)
    }
    /// Achsen, an denen dieser Griff bewegt
    fn free(&self) -> [bool; 3] {
        match self.handle {
            Handle::Move(i) => [i == 0, i == 1, i == 2],
            Handle::Plane(i) => [i != 0, i != 1, i != 2],
            _ => [true; 3],
        }
    }
    /// Woran es gerade einrastet. `corner`: Es geht um Ecken
    pub fn draw(&self, g: &Painter, p: &Proj, corner: bool) {
        if let Some(s) = &self.sides {
            s.draw(g, p);
        }
        let own = self.corner.map(|c| c + self.change.shift);
        for (at, color) in [(self.onto, theme::GOOD), (own.filter(|_| corner), theme::ACCENT)] {
            if let Some(s) = at.and_then(|a| p.at(a)) {
                g.circle(s, 5.0, color.gamma_multiply(0.35), Stroke::new(1.6, color));
            }
        }
    }
    /// Welt und, wo nötig, Text dem Griff nachführen
    fn show(&self, cx: &mut Cx) {
        if let Some(l) = &cx.live {
            let mut w = l.game.world.borrow_mut();
            for (id, from) in &self.ents {
                if let Some(e) = w.get_mut(*id) {
                    let n = cx.ed.look.frame.pose_out(&self.change.pose(from));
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
        let (w, f) = (l.game.world.borrow(), cx.ed.look.frame);
        for (i, from) in &self.items {
            if let Err(e) = pose::apply(&mut cx.ed.docs.p, *i, from, &self.change, &|x, z| f.rise(&w, x, z)) {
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
}
/// Nie auf null oder umgestülpt
fn positive(v: f32, s: f32) -> f32 {
    v.max(s.clamp(0.01, 0.1))
}
