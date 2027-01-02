use super::{Proj, marks::Mark};
use crate::{
    editor::Cx,
    edits::objects,
    inside::View,
    pose,
    theme::{self, icons},
};
use egui::{Align2, Color32, FontId, Painter, Pos2, Stroke};
use glam::Vec3;
use skald_edit::{Item, Kind, Project, ThingKind, Value};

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
    seen: Option<(u64, u64)>,
}
const HALF: f32 = 13.0;
const SOIL: Color32 = Color32::from_rgb(196, 178, 132);

impl Signs {
    pub fn refresh(&mut self, cx: &mut Cx) {
        let r = cx.ed.stand();
        if self.seen == Some(r) || cx.live.is_none() {
            return;
        }
        self.seen = Some(r);
        let (list, p) = (cx.ed.docs.list(), &cx.ed.docs.p);
        let world = cx.live.as_ref().unwrap().game.world.borrow();
        let w = View::new(&world, cx.ed);
        self.all.clear();
        for i in list.iter() {
            if crate::beside::is(i) {
                let v = p.values(i.id);
                let at = v.and_then(|v| super::ways::middle(&w, i, v));
                if let (Some(at), Some((_, icon))) = (at, crate::beside::look(i, v)) {
                    let color = if crate::beside::land(i) { SOIL } else { theme::bright() };
                    self.all.push(Sign { item: i.id.into(), at: at + Vec3::Y, icon, color });
                }
                continue;
            }
            let Some((icon, color)) = look(p, i.id.into(), i.kind, &i.key) else { continue };
            if objects::is_object(p, i.id.into()) {
                let at = super::gizmo::world(cx, i.id.into()).map(|q| q.pos);
                self.all.extend(at.map(|at| Sign { item: i.id.into(), at, icon, color }));
                continue;
            }
            let own = match i.kind {
                Kind::Thing(k) => super::dots::middle(&w, p, i.id.into(), k),
                _ => None,
            };
            let still = |pos: Vec3| pose::Pose { pos, rot: Default::default(), scale: Vec3::ONE, ground: false };
            let Some(mut q) = own.map(still).or_else(|| pose::get(p, i.id.into())) else { continue };
            if q.ground {
                q.pos.y += w.rise(q.pos.x, q.pos.z);
            } else if i.kind == Kind::Thing(ThingKind::Scatter) {
                q.pos.y += w.ground(q.pos.x, q.pos.z);
            }
            self.all.push(Sign { item: i.id.into(), at: q.pos, icon, color });
        }
    }
    pub fn find(&self, cx: &Cx, p: &Proj, m: Pos2) -> Option<Item> {
        let sel = &cx.ed.select;
        let near = |s: &&Sign| p.at(s.at).is_some_and(|a| (a - m).abs().max_elem() < HALF && small(p, s) > 0.35);
        let free = |s: &&Sign| !sel.is_locked(s.item) && !sel.is_hidden(s.item);
        let far = |s: &&Sign| p.cam.pos.distance_squared(s.at);
        self.all.iter().filter(near).filter(free).min_by(|a, b| far(a).total_cmp(&far(b))).map(|s| s.item)
    }
    pub fn marks(&self, cx: &Cx, p: &Proj) -> Vec<Mark> {
        let mark = |s: &Sign| {
            let sel = &cx.ed.select;
            let off = sel.is_locked(s.item) || sel.is_hidden(s.item) || small(p, s) <= 0.35;
            let at = p.at(s.at).filter(|a| p.rect.contains(*a) && !off)?;
            let i = cx.ed.docs.p.info(s.item.thing)?;
            let name = match i.name.is_empty() || objects::is_object(&cx.ed.docs.p, s.item) {
                true => cx.ed.docs.name(s.item),
                false => i.name,
            };
            Some(Mark { name, at, on: sel.has(s.item) })
        };
        self.all.iter().filter_map(mark).collect()
    }
    pub fn inside(&self, p: &Proj, r: egui::Rect) -> impl Iterator<Item = Item> {
        self.all.iter().filter(move |s| p.at(s.at).is_some_and(|a| r.contains(a))).map(|s| s.item)
    }
    pub fn draw(&self, g: &Painter, cx: &Cx, p: &Proj) {
        let sel = &cx.ed.select;
        let mut all: Vec<&Sign> = self.all.iter().filter(|s| !sel.is_hidden(s.item)).collect();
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
            let edge = if on { theme::accent() } else { s.color.gamma_multiply(if over { 1.0 } else { 0.55 }) };
            g.circle_filled(at, r, theme::panel().gamma_multiply(0.82 * k));
            g.circle_stroke(at, r, Stroke::new(if on { 2.0 } else { 1.2 }, edge));
            let c = if on || over { s.color } else { s.color.gamma_multiply(0.9) };
            g.text(at, Align2::CENTER_CENTER, s.icon, FontId::proportional(15.0 * k), c);
        }
    }
}
fn small(p: &Proj, s: &Sign) -> f32 {
    let px = 1.0 / p.metre(s.at);
    (px / 16.0).clamp(0.0, 1.0).sqrt()
}
fn look(p: &Project, i: Item, k: Kind, key: &str) -> Option<(&'static str, Color32)> {
    let glow = |path: &str| tint(p.value(i, path).as_ref());
    Some(match k {
        Kind::Thing(ThingKind::Light) => (icons::LIGHTBULB, glow("color")),
        Kind::Thing(ThingKind::Mist) => (icons::CLOUD_FOG, Color32::from_rgb(170, 196, 222)),
        Kind::Thing(ThingKind::Decal) => (icons::STICKER, Color32::from_rgb(225, 160, 200)),
        Kind::Thing(ThingKind::Indoor) => (icons::HOUSE, Color32::from_rgb(205, 190, 160)),
        Kind::Thing(ThingKind::Volume) => (icons::WIND, Color32::from_rgb(150, 215, 225)),
        Kind::Thing(ThingKind::Joint) => (icons::LINK, Color32::from_rgb(215, 190, 130)),
        Kind::Thing(ThingKind::Rope) => (icons::LINE_SEGMENTS, Color32::from_rgb(200, 175, 140)),
        Kind::Thing(ThingKind::Vehicle) => (icons::CAR, Color32::from_rgb(170, 200, 160)),
        Kind::Thing(ThingKind::Water) => (icons::WAVES, Color32::from_rgb(120, 185, 225)),
        Kind::Thing(ThingKind::Zone) => (icons::BOUNDING_BOX, Color32::from_rgb(140, 210, 190)),
        Kind::Thing(ThingKind::Scatter)
            if p.get(i, "on").is_none() && p.get(i, "along").is_none() && p.get(i, "areas").is_none() =>
        {
            (icons::PLANT, Color32::from_rgb(150, 205, 120))
        }
        _ if objects::is_object(p, i) => return object(p, i),
        Kind::Thing(ThingKind::Entity) => {
            let has = |key: &str| p.get(i, key).is_some();
            match () {
                _ if objects::SEEN.into_iter().any(has) => return None,
                _ if has("fire") => (icons::FIRE, Color32::from_rgb(255, 160, 90)),
                _ if has("light") => (icons::LIGHTBULB, glow("light.color")),
                _ if has("effect") => (icons::SPARKLE, Color32::from_rgb(240, 205, 130)),
                _ => (icons::CUBE_TRANSPARENT, Color32::from_rgb(150, 170, 200)),
            }
        }
        Kind::Table if key == "fire" => (icons::FIRE, Color32::from_rgb(255, 160, 90)),
        _ => return None,
    })
}
fn object(p: &Project, i: Item) -> Option<(&'static str, Color32)> {
    if objects::SEEN.iter().any(|k| p.get(i, k).is_some_and(|v| v != false)) {
        return None;
    }
    let is_copy = p.get(i, "prefab").is_some();
    let has = |k: &str| objects::has(p, i, k);
    Some(match () {
        _ if is_copy && objects::shows(p, i) => return None,
        _ if has("fire") => (icons::FIRE, Color32::from_rgb(255, 160, 90)),
        _ if has("light") => (icons::LIGHTBULB, tint(p.value(i, "light.color").as_ref())),
        _ if has("effect") => (icons::SPARKLE, Color32::from_rgb(240, 205, 130)),
        _ if has("sound") => (icons::SPEAKER_HIGH, Color32::from_rgb(170, 205, 235)),
        _ if has("camera") => (icons::VIDEO_CAMERA, Color32::from_rgb(190, 200, 235)),
        _ if has("vehicle") => (icons::CAR, Color32::from_rgb(170, 200, 160)),
        _ if has("collider") => (icons::CUBE_TRANSPARENT, Color32::from_rgb(150, 170, 200)),
        _ if !is_copy && objects::is_empty(p, i) => (icons::CIRCLE_DASHED, Color32::from_rgb(175, 180, 190)),
        _ => return None,
    })
}
fn tint(v: Option<&Value>) -> Color32 {
    crate::tree::bright(v.and_then(pose::vec3).unwrap_or(Vec3::ONE))
}
