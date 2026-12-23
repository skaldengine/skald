//! Einen Platz finden statt Koordinaten raten: `on`, `against`, `beside`, `facing`, `reachable from`.
//! Vorschläge entstehen auf echten Flächen, dann zählt, wie eben, frei, erreichbar und sichtbar sie sind.
mod guess;
mod judge;
pub mod write;

use super::{
    space::{Shape, Space},
    walk::Walk,
};
use glam::{Mat4, Quat, Vec3};
use skald_core::world::World;
use skald_render::Camera;
use std::sync::Arc;

/// Was gewünscht ist. Dinge sind Kennungen in der Welt.
pub struct Wish<'a> {
    pub w: &'a World,
    pub space: &'a Space,
    pub shape: Arc<Shape>,
    pub scale: Vec3,
    /// Das Ding selbst, falls es schon dasteht: Es ist sich nicht im Weg
    pub own: u32,
    pub on: On,
    pub against: Option<u32>,
    pub beside: Option<(u32, Side)>,
    pub facing: Facing,
    /// Abstand zu `beside` in Metern
    pub gap: f32,
    pub walk: Option<Walk>,
    pub near: Vec3,
    pub far: f32,
    pub cam: Camera,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum On {
    /// Gelände oder was sonst Boden ist
    Ground,
    Thing(u32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Any,
    Left,
    Right,
    Front,
    Back,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Facing {
    /// Von der Wand weg, sonst zur Kamera
    Free,
    Camera,
    Point(Vec3),
    Yaw(f32),
}
/// Ein Vorschlag
#[derive(Clone, Debug)]
pub struct Spot {
    pub pos: Vec3,
    /// Grad, wie in der Szene
    pub yaw: f32,
    pub on: u32,
    pub score: f32,
    pub why: Vec<String>,
}
impl Spot {
    pub fn xform(&self, scale: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(scale, Quat::from_rotation_y(self.yaw.to_radians()), self.pos)
    }
}
/// Die besten `n`, weit genug auseinander. Sonst: woran es am häufigsten scheiterte
pub fn spots(q: &Wish, n: usize) -> Result<Vec<Spot>, String> {
    let mut fails = std::collections::BTreeMap::<String, usize>::new();
    let mut good: Vec<Spot> = vec![];
    for s in guess::all(q) {
        match judge::judge(q, s) {
            Ok(s) => good.push(s),
            Err(e) => *fails.entry(e).or_default() += 1,
        }
    }
    good.sort_by(|a, b| b.score.total_cmp(&a.score));
    let apart = (q.shape.max - q.shape.min).with_y(0.0).length() * q.scale.max_element() * 0.8 + 0.2;
    let mut out: Vec<Spot> = vec![];
    for s in good {
        if out.len() < n && out.iter().all(|o| o.pos.distance(s.pos) > apart) {
            out.push(s);
        }
    }
    if !out.is_empty() {
        return Ok(out);
    }
    let mut why: Vec<_> = fails.into_iter().collect();
    why.sort_by_key(|w| std::cmp::Reverse(w.1));
    let why: Vec<_> = why.into_iter().take(3).map(|(w, n)| format!("{n} times {w}")).collect();
    Err(if why.is_empty() { "there is no surface to stand on".into() } else { why.join(", ") })
}
