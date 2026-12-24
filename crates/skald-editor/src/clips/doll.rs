//! Die Figur als Knochen: wo in einem Augenblick Hände, Füße und Klinge sind. Gerechnet wird nur, was jemand ansieht.
use crate::{editor::Cx, lens::Lens};
use egui::{Color32, Painter, Stroke, pos2};
use glam::Vec3;
use skald_core::world::{Figure, Puppet};
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub struct Doll {
    who: String,
    /// Stand des Textes, dem sie entspricht
    seen: u64,
    puppet: Option<Arc<Puppet>>,
    /// Animation und Zeit in Millisekunden
    poses: HashMap<(String, i32), Arc<Figure>>,
}

/// Die Figur, die gerade vormacht. `None`: Sie lässt sich nicht lesen, oder das Spiel lädt noch
pub fn ready(cx: &mut Cx) -> Option<Arc<Puppet>> {
    let (who, r) = (cx.ed.clips.who.clone(), cx.ed.docs.p.revision());
    if (&cx.ed.clips.doll.who, cx.ed.clips.doll.seen) == (&who, r) {
        return cx.ed.clips.doll.puppet.clone();
    }
    // Die Texte der Welt sind erst im nächsten Bild so weit
    let mut a = cx.live.as_ref()?.a.clone();
    a.unsaved = Default::default();
    a.unsaved.replace(cx.ed.docs.p.unsaved());
    let d = &mut cx.ed.clips.doll;
    let old = d.puppet.take().filter(|_| d.who == who);
    let puppet = match Puppet::load(&a, &who, old.as_deref()) {
        Ok(p) => Some(Arc::new(p)),
        // Halb getippt: Es gilt der letzte Stand
        Err(e) => {
            log::debug!("{e:#}");
            old
        }
    };
    *d = Doll { who, seen: r, puppet, poses: HashMap::new() };
    d.puppet.clone()
}
/// Haltung in einem Augenblick
pub fn at(cx: &mut Cx, p: &Puppet, clip: &str, t: f32) -> Option<Arc<Figure>> {
    let key = (clip.to_string(), (t * 1e3).round() as i32);
    let all = &mut cx.ed.clips.doll.poses;
    if let Some(f) = all.get(&key) {
        return Some(f.clone());
    }
    // Beim Abspielen kommen immer neue dazu
    if all.len() > 600 {
        all.clear();
    }
    let f = Arc::new(p.at(clip, t)?);
    all.insert(key, f.clone());
    Some(f)
}
/// Strich von einem Punkt zum anderen
pub fn stroke(g: &Painter, l: &Lens, a: Vec3, b: Vec3, s: impl Into<Stroke>) {
    if let (Some(a), Some(b)) = (l.at(a), l.at(b)) {
        g.line_segment([a, b], s);
    }
}
/// Umriss einer Haltung: ein Strich je Glied, ein Kreis für den Kopf, dazu die Klinge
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
/// Röhre von `a` nach `b`, so dick wie `r`: So groß ist, was trifft und was getroffen wird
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
/// Kurzer Text mit dunklem Rand, damit er auf jedem Bild zu lesen ist
pub fn label(g: &Painter, at: egui::Pos2, anchor: egui::Align2, text: &str, ink: Color32) {
    let font = egui::FontId::proportional(11.5);
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        g.text(pos2(at.x + x, at.y + y), anchor, text, font.clone(), crate::theme::GAP);
    }
    g.text(at, anchor, text, font, ink);
}
