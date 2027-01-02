mod yard;

use super::{Proj, flat};
use crate::{
    editor::Cx,
    edits::objects,
    inside::View,
    pose,
    theme::{self, picture::ACCENT},
};
use egui::{Color32, Painter, Shape, Stroke};
use glam::{Mat4, Quat, Vec3};
use skald_edit::{Item, Kind, ThingKind};
use std::f32::consts::TAU;

pub struct Wire<'a> {
    pub g: &'a Painter,
    pub p: &'a Proj,
    pub stroke: Stroke,
}
impl Wire<'_> {
    pub fn line(&self, a: Vec3, b: Vec3) {
        if let Some(l) = self.p.line(a, b) {
            self.g.line_segment(l, self.stroke);
        }
    }
    pub fn path(&self, pts: impl IntoIterator<Item = Vec3>) {
        let mut run = vec![];
        for p in pts {
            match self.p.at(p) {
                Some(s) => run.push(s),
                None => self.g.extend([Shape::line(std::mem::take(&mut run), self.stroke)]),
            }
        }
        self.g.add(Shape::line(run, self.stroke));
    }
    pub fn circle(&self, m: Vec3, u: Vec3, v: Vec3) {
        const N: usize = 72;
        self.path((0..=N).map(|i| {
            let a = i as f32 / N as f32 * TAU;
            m + u * a.cos() + v * a.sin()
        }));
    }
    pub fn ball(&self, x: Mat4) {
        let [u, v, w] = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| x.transform_vector3(a));
        let m = x.w_axis.truncate();
        self.circle(m, u, v);
        self.circle(m, v, w);
        self.circle(m, w, u);
    }
    pub fn cube(&self, x: Mat4) {
        let c = |i: usize| {
            let s = |b: usize| if i >> b & 1 == 1 { 1.0 } else { -1.0 };
            x.transform_point3(Vec3::new(s(0), s(1), s(2)))
        };
        for i in 0..8 {
            for b in (0..3).filter(|b| i >> b & 1 == 0) {
                self.line(c(i), c(i | 1 << b));
            }
        }
    }
    fn pillar(&self, x: Mat4, r: f32, h: f32, round: bool) {
        let [u, v] = [Vec3::X, Vec3::Z].map(|a| x.transform_vector3(a * r));
        for y in [-h, h] {
            let m = x.transform_point3(Vec3::Y * y);
            self.circle(m, u, v);
            if round {
                let up = x.transform_vector3(Vec3::Y * r * y.signum());
                for a in [u, v] {
                    self.path((0..=18).map(|i| {
                        let t = i as f32 / 18.0 * TAU * 0.5;
                        m + a * t.cos() + up * t.sin()
                    }));
                }
            }
        }
        for a in [u, -u, v, -v] {
            self.line(x.transform_point3(Vec3::Y * h) + a, x.transform_point3(Vec3::Y * -h) + a);
        }
    }
}

pub fn draw(g: &Painter, cx: &Cx, p: &Proj) {
    if let (Some(h), Some(l), true) = (cx.ed.select.hover, &cx.live, cx.ed.look.flat) {
        let (w, p) = (l.game.world.borrow(), &cx.ed.look.world());
        let line = Wire { g, p, stroke: Stroke::new(1.0, theme::bright()) };
        cx.ed.docs.map.ids(h).iter().filter_map(|id| w.get(*id)).for_each(|e| flat::frame(&line, &w, e));
    }
    for i in cx.ed.select.items().iter().rev().take(40) {
        one(g, cx, p, *i);
    }
}
fn one(g: &Painter, cx: &Cx, p: &Proj, i: Item) {
    let (docs, live) = (&cx.ed.docs, cx.live.as_ref());
    let (Some(info), Some(l)) = (docs.p.info(i.thing), live) else { return };
    let world = l.game.world.borrow();
    let w = View::new(&world, cx.ed);
    if let Kind::Thing(k) = info.kind {
        let at = pose::get(&docs.p, i);
        yard::draw(&Wire { g, p, stroke: Stroke::NONE }, &w, &docs.p, i, k, at);
    }
    let Some(pose) = super::gizmo::world(cx, i) else { return };
    let num = |k: &str| docs.p.value(i, k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let vec = |k: &str| docs.p.value(i, k).as_ref().and_then(pose::vec3).unwrap_or_default();
    let line = |c: Color32| Wire { g, p, stroke: Stroke::new(1.3, c) };
    let lamp = |at: Vec3, path: &str| {
        if w.is_flat() {
            return line(ACCENT.gamma_multiply(0.5)).circle(at.with_z(0.0), Vec3::X * num(path), Vec3::Y * num(path));
        }
        line(ACCENT.gamma_multiply(0.5)).ball(Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(num(path))));
    };
    let bound = |m: Vec3, h: Vec3| Mat4::from_scale_rotation_translation(h, Quat::IDENTITY, m);
    let is_object = objects::is_object(&docs.p, i);
    match info.kind {
        Kind::Thing(ThingKind::Light) => lamp(pose.pos, "range"),
        Kind::Thing(ThingKind::Mist) => line(theme::link()).ball(bound(pose.pos, vec("size"))),
        Kind::Thing(ThingKind::Indoor) => {
            let half = vec("size") * 0.5;
            line(theme::link()).cube(Mat4::from_scale_rotation_translation(half, pose.rot, pose.pos));
        }
        Kind::Thing(ThingKind::Zone) => {
            let s = vec("size");
            line(theme::good()).cube(bound(pose.pos + Vec3::Y * 10.0, Vec3::new(s.x * 0.5, 10.0, s.z * 0.5)));
        }
        Kind::Thing(ThingKind::Water) => {
            let s = vec("size");
            line(theme::link()).cube(bound(pose.pos, Vec3::new(s.x * 0.5, 0.0, s.z * 0.5)));
        }
        Kind::Thing(ThingKind::Scatter) => {
            for r in [vec("radius").x, vec("radius").z] {
                let at = |a: f32| {
                    let (x, z) = (pose.pos.x + r * a.cos(), pose.pos.z + r * a.sin());
                    Vec3::new(x, w.ground(x, z) + 0.05, z)
                };
                line(theme::good()).path((0..=120).map(|k| at(k as f32 / 120.0 * TAU)));
            }
        }
        kind if is_object || matches!(kind, Kind::Thing(ThingKind::Entity | ThingKind::Place)) => {
            let lit = match is_object {
                true => objects::has(&docs.p, i, "light"),
                false => docs.p.get(i.thing, "light").is_some(),
            };
            if lit {
                let at = match (w.is_flat(), docs.p.value(i, "light.pos")) {
                    (true, Some(v)) => {
                        let n = |i: usize| v.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        Vec3::new(n(0), n(1), 0.0) * pose.scale
                    }
                    _ => vec("light.pos"),
                };
                lamp(pose.pos + pose.rot * at, "light.range");
            }
            wheels(&line(theme::good()), cx, i);
            let p = &cx.ed.look.world();
            let line = |c: Color32| Wire { g, p, stroke: Stroke::new(1.3, c) };
            for e in docs.map.ids(i).iter().take(200).filter_map(|id| w.get(*id)) {
                flat::frame(&line(ACCENT), &w, e);
                flat::body(&line(theme::good().gamma_multiply(0.8)), e);
                if let Some(b) = &e.body {
                    solid(&line(theme::good().gamma_multiply(0.8)), &b.desc, e);
                }
            }
        }
        _ => {}
    }
}
fn wheels(w: &Wire, cx: &Cx, i: Item) {
    let p = &cx.ed.docs.p;
    let own = Some(i).filter(|i| objects::has(p, *i, "wheel"));
    for i in own.into_iter().chain(objects::wheels_below(p, i)) {
        let Some(at) = super::gizmo::world(cx, i) else { continue };
        let r = p.value(i, "wheel.radius").and_then(|v| v.as_f64()).unwrap_or(0.35) as f32 * at.scale.x;
        w.circle(at.pos, at.rot * Vec3::Y * r, at.rot * Vec3::Z * r);
    }
}
fn solid(w: &Wire, d: &skald_core::scene::ColliderDesc, e: &skald_core::world::Entity) {
    let x = Mat4::from_rotation_translation(e.rot, e.pos + e.rot * (d.offset * e.scale));
    let s = |i: usize| d.size.get(i).copied().unwrap_or(0.5);
    let wide = e.scale.x.max(e.scale.z);
    match d.shape.as_str() {
        "box" => w.cube(x * Mat4::from_scale(Vec3::new(s(0), s(1), s(2)) * e.scale)),
        "sphere" => w.ball(x * Mat4::from_scale(Vec3::splat(s(0) * e.scale.max_element()))),
        "capsule" => w.pillar(x, s(0) * wide, s(1) * e.scale.y, true),
        "cylinder" => w.pillar(x, s(0) * wide, s(1) * e.scale.y, false),
        _ => {}
    }
}
