//! Symbole für alles, was man im Bild sonst nicht sieht: Lichter, Feuer, Dunst, Zonen, Bewuchs, unsichtbare Wände.
use super::Proj;
use crate::{
    editor::Cx,
    pose,
    theme::{self, icons},
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Stroke};
use glam::Vec3;
use skald_edit::{Item, Kind, Project, ThingKind, Value};
use std::collections::HashSet;

/// Ein Symbol in der Welt
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub item: Item,
    pub at: Vec3,
    pub icon: &'static str,
    pub color: Color32,
}
#[derive(Default)]
pub struct Signs {
    pub all: Vec<Sign>,
    seen: Option<u64>,
}
const HALF: f32 = 13.0;

impl Signs {
    /// Nach jeder Änderung am Text neu sammeln
    pub fn refresh(&mut self, cx: &mut Cx) {
        let r = cx.ed.docs.p.revision();
        if self.seen == Some(r) || cx.live.is_none() {
            return;
        }
        self.seen = Some(r);
        let (list, p) = (cx.ed.docs.list(), &cx.ed.docs.p);
        let w = cx.live.as_ref().unwrap().game.world.borrow();
        self.all.clear();
        for i in list.iter() {
            let Some((icon, color)) = look(p, i.id.into(), i.kind, &i.key) else { continue };
            let Some(mut q) = pose::get(p, i.id.into()) else { continue };
            if q.ground || i.kind == Kind::Thing(ThingKind::Scatter) {
                q.pos.y += w.ground(q.pos.x, q.pos.z);
            }
            self.all.push(Sign { item: i.id.into(), at: q.pos, icon, color });
        }
    }
    /// Symbol unter der Maus, das nächste gewinnt
    pub fn find(&self, cx: &Cx, p: &Proj, m: Pos2) -> Option<Item> {
        let sel = &cx.ed.select;
        let near = |s: &&Sign| p.at(s.at).is_some_and(|a| (a - m).abs().max_elem() < HALF && small(p, s) > 0.35);
        let free = |s: &&Sign| !sel.locked.contains(&s.item.thing) && !sel.hidden.contains(&s.item.thing);
        let far = |s: &&Sign| p.cam.pos.distance_squared(s.at);
        self.all.iter().filter(near).filter(free).min_by(|a, b| far(a).total_cmp(&far(b))).map(|s| s.item)
    }
    pub fn inside(&self, p: &Proj, r: egui::Rect) -> impl Iterator<Item = Item> {
        self.all.iter().filter(move |s| p.at(s.at).is_some_and(|a| r.contains(a))).map(|s| s.item)
    }
    pub fn draw(&self, g: &Painter, cx: &Cx, p: &Proj) {
        let sel = &cx.ed.select;
        let hidden: &HashSet<_> = &sel.hidden;
        let mut all: Vec<&Sign> = self.all.iter().filter(|s| !hidden.contains(&s.item.thing)).collect();
        let far = |s: &Sign| p.cam.pos.distance_squared(s.at);
        all.sort_by(|a, b| far(b).total_cmp(&far(a)));
        for s in all {
            let (Some(at), k) = (p.at(s.at), small(p, s)) else { continue };
            let (on, over) = (sel.has(s.item), sel.hover == Some(s.item));
            if !g.clip_rect().expand(20.0).contains(at) || k < 0.2 && !on {
                continue;
            }
            let k = if on || over { 1.0 } else { k };
            let r = HALF * k;
            let edge = if on { theme::ACCENT } else { s.color.gamma_multiply(if over { 1.0 } else { 0.55 }) };
            g.circle_filled(at, r, theme::PANEL.gamma_multiply(0.82 * k));
            g.circle_stroke(at, r, Stroke::new(if on { 2.0 } else { 1.2 }, edge));
            let c = if on || over { s.color } else { s.color.gamma_multiply(0.9) };
            g.text(at, Align2::CENTER_CENTER, s.icon, FontId::proportional(15.0 * k), c);
        }
    }
}
/// Ferne Symbole schrumpfen, damit eine große Szene nicht zuwächst
fn small(p: &Proj, s: &Sign) -> f32 {
    let px = 1.0 / p.metre(s.at);
    (px / 16.0).clamp(0.0, 1.0).sqrt()
}
fn look(p: &Project, i: Item, k: Kind, key: &str) -> Option<(&'static str, Color32)> {
    let glow = |path: &str| tint(p.value(i, path).as_ref());
    Some(match k {
        Kind::Thing(ThingKind::Light) => (icons::LIGHTBULB, glow("color")),
        Kind::Thing(ThingKind::Mist) => (icons::CLOUD_FOG, Color32::from_rgb(170, 196, 222)),
        Kind::Thing(ThingKind::Indoor) => (icons::HOUSE, Color32::from_rgb(205, 190, 160)),
        Kind::Thing(ThingKind::Zone) => (icons::BOUNDING_BOX, Color32::from_rgb(140, 210, 190)),
        Kind::Thing(ThingKind::Scatter) if p.get(i, "on").is_none() && p.get(i, "along").is_none() => {
            (icons::PLANT, Color32::from_rgb(150, 205, 120))
        }
        Kind::Thing(ThingKind::Entity) => {
            let has = |key: &str| p.get(i, key).is_some();
            match () {
                _ if has("model") || has("character") => return None,
                _ if has("fire") => (icons::FIRE, Color32::from_rgb(255, 160, 90)),
                _ if has("light") => (icons::LIGHTBULB, glow("light.color")),
                _ => (icons::CUBE_TRANSPARENT, Color32::from_rgb(150, 170, 200)),
            }
        }
        Kind::Table if key == "fire" => (icons::FIRE, Color32::from_rgb(255, 160, 90)),
        _ => return None,
    })
}
/// Lichtfarbe, so hell wie möglich
fn tint(v: Option<&Value>) -> Color32 {
    let c = v.and_then(pose::vec3).unwrap_or(Vec3::ONE);
    let c = (c / c.max_element().max(1e-3)).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2) * 255.0;
    Color32::from_rgb(c.x as u8, c.y as u8, c.z as u8)
}
