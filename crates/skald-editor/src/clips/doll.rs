use crate::{editor::Cx, lens::Lens};
use egui::{Color32, Painter, Stroke, pos2};
use glam::Vec3;
use skald_core::world::{Figure, Puppet};
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub struct Doll {
    who: String,
    seen: u64,
    puppet: Option<Arc<Puppet>>,
    poses: HashMap<(String, i32), Arc<Figure>>,
}

pub fn ready(cx: &mut Cx) -> Option<Arc<Puppet>> {
    let (who, r) = (cx.ed.clips.who.clone(), cx.ed.docs.p.revision());
    if (&cx.ed.clips.doll.who, cx.ed.clips.doll.seen) == (&who, r) {
        return cx.ed.clips.doll.puppet.clone();
    }
    let mut a = cx.live.as_ref()?.a.clone();
    a.unsaved = Default::default();
    a.unsaved.replace(cx.ed.docs.p.unsaved());
    let d = &mut cx.ed.clips.doll;
    let old = d.puppet.take().filter(|_| d.who == who);
    let puppet = match Puppet::load(&a, &who, old.as_deref()) {
        Ok(p) => Some(Arc::new(p)),
        Err(e) => {
            log::debug!("{e:#}");
            old
        }
    };
    *d = Doll { who, seen: r, puppet, poses: HashMap::new() };
    d.puppet.clone()
}
pub fn at(cx: &mut Cx, p: &Puppet, clip: &str, t: f32) -> Option<Arc<Figure>> {
    let key = (clip.to_string(), (t * 1e3).round() as i32);
    let all = &mut cx.ed.clips.doll.poses;
    if let Some(f) = all.get(&key) {
        return Some(f.clone());
    }
    if all.len() > 600 {
        all.clear();
    }
    let f = Arc::new(p.at(clip, t)?);
    all.insert(key, f.clone());
    Some(f)
}
pub fn stroke(g: &Painter, l: &Lens, a: Vec3, b: Vec3, s: impl Into<Stroke>) {
    if let (Some(a), Some(b)) = (l.at(a), l.at(b)) {
        g.line_segment([a, b], s);
    }
}
pub fn outline(g: &Painter, l: &Lens, p: &Puppet, f: &Figure, ink: Color32, wide: f32) {
    for (a, b) in p.rig().limbs() {
        stroke(g, l, f.bones[a].1, f.bones[b].1, (wide, ink));
    }
    if let Some(b) = p.rig().bone("head").filter(|_| p.rig().human()) {
        let (q, at) = f.bones[b];
        let mid = at + q * Vec3::Y * 0.09 * p.unit();
        if let (Some(m), Some(k)) = (l.at(mid), l.scale(mid)) {
            g.circle_stroke(m, 0.1 * p.unit() * k, (wide, ink));
        }
    }
    if let Some((a, b, _)) = p.blade(f) {
        stroke(g, l, a, b, (wide, ink));
    }
}
pub fn tube(g: &Painter, l: &Lens, (a, b, r): (Vec3, Vec3, f32), ink: Color32) {
    let (Some(p), Some(q), Some(k), Some(m)) = (l.at(a), l.at(b), l.scale(a), l.scale(b)) else { return };
    let s = Stroke::new(1.2, ink);
    let across = (q - p).normalized().rot90();
    if across.is_finite() && (q - p).length() > 1.0 {
        g.line_segment([p + across * r * k, q + across * r * m], s);
        g.line_segment([p - across * r * k, q - across * r * m], s);
    }
    g.circle(p, r * k, ink.gamma_multiply(0.12), s);
    g.circle(q, r * m, ink.gamma_multiply(0.12), s);
}
pub fn label(g: &Painter, at: egui::Pos2, anchor: egui::Align2, text: &str, ink: Color32) {
    let font = egui::FontId::proportional(11.5);
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        g.text(pos2(at.x + x, at.y + y), anchor, text, font.clone(), crate::theme::gap());
    }
    g.text(at, anchor, text, font, ink);
}
