//! Zustand eines Dings, soweit er in den Spielstand gehört. Gespeichert wird nur der Unterschied zum Anfang.
use super::{body::Made, look::lamp};
use crate::{
    scene::{
        ColliderDesc,
        flat2d::{SpriteDesc, puppet::Marks},
        object::Place,
    },
    world::{AttachTo, Entity, Link, World},
};
use anyhow::Result;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use skald_render::Shade;
use std::{collections::BTreeMap, sync::Arc};

/// Das Bild eines Dings in 2D
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paint {
    pub image: String,
    pub clip: String,
    /// Die Bewegung ist zu Ende und bleibt so stehen
    pub done: bool,
    pub flip: bool,
    pub flop: bool,
    pub alpha: f32,
    /// Was ein Skript an den Knochen einer Figur geändert hat
    #[serde(default, skip_serializing_if = "Marks::is_empty")]
    pub bones: Marks,
    /// Alles Weitere aus `sprite`, wenn ein Skript daran etwas geändert hat: Reihenfolge, Rand, Werte des Shaders …
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest: Option<Box<SpriteDesc>>,
}
/// Ohne das, was in `Paint` schon einzeln steht
fn rest(d: &SpriteDesc) -> Box<SpriteDesc> {
    let (image, clip) = (String::new(), String::new());
    Box::new(SpriteDesc { image, clip, flip: false, flop: false, alpha: 1.0, ..d.clone() })
}
impl World {
    /// Bild und Bewegung wie im Spielstand. Was zu Ende war, bleibt zu Ende
    pub(super) fn redraw(&mut self, id: u32, p: Paint) -> Result<()> {
        let old = self.get(id).and_then(|e| e.sprite.as_ref()).map(|s| s.desc.clone());
        let Some(old) = old else { return Ok(()) };
        if old.image != p.image || p.rest.is_some() {
            let new = SpriteDesc { image: p.image, clip: String::new(), ..p.rest.map_or(old, |r| *r) };
            self.set_sprite(id, &new)?;
        }
        let Some(s) = self.get_mut(id).and_then(|e| e.sprite.as_mut()) else { return Ok(()) };
        (s.desc.flip, s.desc.flop, s.alpha) = (p.flip, p.flop, p.alpha.clamp(0.0, 1.0));
        if !p.clip.is_empty() {
            s.go(&p.clip, None, false)?;
        }
        if p.done {
            s.play.finish(&s.drawn.sheet.clips);
        }
        let sheet = &s.drawn.sheet;
        if let (Some(rig), Some(q)) = (&mut s.rig, &sheet.puppet) {
            rig.set_marks(q, &sheet.clips, &p.bones);
        }
        Ok(())
    }
}
/// Form eines Festkörpers und seine Masse in kg
type Solid = (Arc<ColliderDesc>, f32);

#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pos: Vec3,
    rot: Quat,
    scale: Vec3,
    /// Blickrichtung von Figuren
    yaw: Option<f32>,
    visible: bool,
    model: String,
    glow: f32,
    dissolve: f32,
    tint: [f32; 4],
    dirt: f32,
    mark: u8,
    shade: Option<Arc<Shade>>,
    light: Option<f32>,
    fire: Option<f32>,
    name: String,
    snow: f32,
    dirt_color: [f32; 3],
    channels: u8,
    climb: Option<bool>,
    fire_tint: Option<[f32; 3]>,
    paint: Option<Arc<BTreeMap<String, String>>>,
    lamp: Option<Value>,
    /// Festkörper an
    solid: Option<bool>,
    body: Option<Solid>,
    /// Hängt an etwas
    hung: bool,
    sprite: Option<Paint>,
    /// Anteil der Schwere in 2D
    gravity: Option<f32>,
}
/// Kleinere Verschiebungen sind nur das Zittern der Physik
const NEAR: f32 = 0.02;

fn round(v: f32) -> Value {
    json!((v as f64 * 1e4).round() / 1e4)
}
fn list(v: &[f32]) -> Value {
    Value::Array(v.iter().map(|v| round(*v)).collect())
}
fn floats<const N: usize>(v: &Value) -> Option<[f32; N]> {
    let v: Vec<f32> = v.as_array()?.iter().filter_map(|v| v.as_f64().map(|v| v as f32)).collect();
    v.try_into().ok().filter(|v: &[f32; N]| v.iter().all(|v| v.is_finite()))
}
impl Thing {
    pub fn stand(&self) -> (Vec3, Quat) {
        (self.pos, self.rot)
    }
    pub fn of(e: &Entity) -> Self {
        Self {
            pos: e.pos,
            rot: e.rot,
            scale: e.scale,
            yaw: e.char.as_ref().map(|c| c.yaw),
            visible: e.visible,
            model: e.model.clone(),
            glow: e.glow,
            dissolve: e.dissolve,
            tint: e.tint,
            dirt: e.dirt,
            mark: e.mark,
            shade: e.shade.clone(),
            light: e.light.as_ref().map(|l| l.strength()),
            fire: e.fire.as_ref().map(|f| f.power),
            name: e.name.clone(),
            snow: e.snow,
            dirt_color: e.dirt_color,
            channels: e.channels,
            climb: e.climb,
            fire_tint: e.fire.as_ref().map(|f| f.tint),
            paint: e.paint.clone(),
            lamp: lamp(e),
            solid: e.body.as_ref().map(|b| b.on).or(e.body2.as_ref().map(|b| b.wish)),
            hung: e.is_child(),
            body: e.body.as_ref().map(|b| (b.desc.clone(), b.mass)),
            sprite: e.sprite.as_ref().map(|s| Paint {
                image: s.desc.image.clone(),
                clip: s.clip().into(),
                done: s.play.done,
                flip: s.desc.flip,
                flop: s.desc.flop,
                alpha: s.alpha,
                bones: s.bones(),
                rest: Some(rest(&s.desc)),
            }),
            gravity: e.body2.as_ref().map(|b| b.desc.gravity),
        }
    }
    /// Was seit `base` anders ist
    pub fn since(&self, base: &Self) -> Map<String, Value> {
        let mut m = Map::new();
        // Das meiste steht noch da wie am Anfang
        if self == base {
            return m;
        }
        let mut put = |k: &str, new: bool, v: Value| {
            if new {
                m.insert(k.into(), v);
            }
        };
        let apart = |a: f32, b: f32| (a - b).abs() > 1e-3;
        let apart_some = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (Some(a), Some(b)) => apart(a, b),
            (a, b) => a.is_some() != b.is_some(),
        };
        put("pos", self.pos.distance(base.pos) > NEAR, list(&self.pos.to_array()));
        let turned = self.yaw.is_none() && self.rot.dot(base.rot).abs() < 0.9998;
        put("rot", turned, list(&self.rot.to_array()));
        put("scale", self.scale.distance(base.scale) > 1e-3, list(&self.scale.to_array()));
        let yaw = |a: f32, b: f32| ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() > 0.5;
        put("yaw", self.yaw.zip(base.yaw).is_some_and(|(a, b)| yaw(a, b)), round(self.yaw.unwrap_or(0.0)));
        put("visible", self.visible != base.visible, json!(self.visible));
        put("model", self.model != base.model, json!(self.model));
        put("glow", apart(self.glow, base.glow), round(self.glow));
        put("dissolve", apart(self.dissolve, base.dissolve), round(self.dissolve));
        put("tint", self.tint.iter().zip(base.tint).any(|(a, b)| apart(*a, b)), list(&self.tint));
        put("dirt", apart(self.dirt, base.dirt), round(self.dirt));
        put("mark", self.mark != base.mark, json!(self.mark));
        put("shade", self.shade != base.shade, json!(self.shade.as_deref()));
        put("light", apart_some(self.light, base.light), round(self.light.unwrap_or(0.0)));
        put("fire", apart_some(self.fire, base.fire), round(self.fire.unwrap_or(0.0)));
        put("name", self.name != base.name, json!(self.name));
        put("snow", apart(self.snow, base.snow), round(self.snow));
        let other = |a: &[f32; 3], b: &[f32; 3]| a.iter().zip(b).any(|(a, b)| apart(*a, *b));
        put("dirt_color", other(&self.dirt_color, &base.dirt_color), list(&self.dirt_color));
        put("channels", self.channels != base.channels, json!(self.channels));
        put("climb", self.climb != base.climb, json!(self.climb));
        let tint = self.fire_tint.filter(|t| other(t, &base.fire_tint.unwrap_or([1.0; 3])));
        put("fire_tint", tint.is_some(), list(&tint.unwrap_or_default()));
        put("paint", self.paint != base.paint, json!(self.paint.as_deref()));
        put("lamp", self.lamp.is_some() && self.lamp != base.lamp, json!(self.lamp));
        put("solid", self.solid != base.solid, json!(self.solid));
        // Ein Gast macht lose Dinge fest, das ist keine Änderung am Ding
        let other = |new: &Solid, old: &Solid| new.0 != old.0 || new.1 > 0.0 && apart(new.1, old.1);
        let made = self.body.as_ref().filter(|b| base.body.as_ref().is_none_or(|o| other(b, o)));
        let made = made.map(|(d, mass)| Made { desc: (**d).clone(), mass: *mass });
        put("body", made.is_some(), json!(made));
        put("free", base.hung && !self.hung, json!(true));
        let usual = base.sprite.as_ref().and_then(|b| b.rest.as_ref());
        let sprite = self.sprite.clone().map(|s| Paint { rest: s.rest.filter(|r| Some(r) != usual), ..s });
        put("sprite", self.sprite != base.sprite, json!(sprite));
        put("gravity", apart_some(self.gravity, base.gravity), round(self.gravity.unwrap_or(1.0)));
        m
    }
}
/// Gespeicherte Werte auf das Ding übertragen, ohne den Festkörper. Unlesbares bleibt beim Anfangswert
pub fn put_on(e: &mut Entity, m: &Map<String, Value>) {
    let num = |k: &str| m.get(k).and_then(Value::as_f64).map(|v| v as f32).filter(|v| v.is_finite());
    if let Some(p) = m.get("pos").and_then(floats::<3>) {
        e.pos = p.into();
    }
    if let Some(r) = m.get("rot").and_then(floats::<4>) {
        e.rot = Quat::from_array(r).normalize();
    }
    if let Some(s) = m.get("scale").and_then(floats::<3>) {
        e.scale = s.into();
    }
    if let Some(v) = m.get("visible").and_then(Value::as_bool) {
        e.visible = v;
    }
    if let Some(t) = m.get("tint").and_then(floats::<4>) {
        e.tint = t;
    }
    if let Some(s) = m.get("shade") {
        e.shade = serde_json::from_value(s.clone()).ok().map(Arc::new);
    }
    if let (Some(g), Some(b)) = (num("gravity"), &mut e.body2) {
        b.desc.gravity = g;
    }
    e.glow = num("glow").unwrap_or(e.glow);
    e.dirt = num("dirt").unwrap_or(e.dirt);
    e.mark = num("mark").map_or(e.mark, |v| v as u8);
    e.dissolve = num("dissolve").unwrap_or(e.dissolve);
    if let Some(p) = num("light") {
        e.light.get_or_insert_with(Default::default).power = Some(p);
    }
    if let Some(p) = num("fire") {
        e.fire.get_or_insert_with(Default::default).power = p;
    }
    if let (Some(t), Some(f)) = (m.get("fire_tint").and_then(floats::<3>), &mut e.fire) {
        f.tint = t;
    }
    if let Some(n) = m.get("name").and_then(Value::as_str) {
        e.name = n.into();
    }
    e.snow = num("snow").unwrap_or(e.snow);
    e.dirt_color = m.get("dirt_color").and_then(floats::<3>).unwrap_or(e.dirt_color);
    e.channels = m.get("channels").and_then(Value::as_u64).map_or(e.channels, |c| c as u8);
    e.climb = m.get("climb").map_or(e.climb, Value::as_bool);
    let p = e.pos;
    if let Some(c) = &mut e.char {
        c.yaw = num("yaw").unwrap_or(c.yaw);
        c.stance = crate::world::Stance { rope: p, last: p, ..Default::default() };
        c.anim.reset();
    }
    e.prev = e.xform();
}
/// Woran etwas hängt: Schlüssel des Trägers, Stelle, Lage daran
pub fn hold(a: &Link, by: &str) -> Value {
    let at = match a.socket {
        AttachTo::Root => json!("below"),
        AttachTo::Fixed => json!("root"),
        AttachTo::Hand(i) => json!(format!("hand{i}")),
        AttachTo::Bone(i) => json!(i),
    };
    let local = Mat4::from_scale_rotation_translation(a.local.scale, a.local.rot, a.local.pos);
    json!({"by": by, "at": at, "local": list(&local.to_cols_array())})
}
pub fn held(v: &Value, parent: impl Fn(&str) -> Option<u32>) -> Option<Link> {
    let socket = match v.get("at")? {
        Value::String(s) if s == "below" => AttachTo::Root,
        Value::String(s) if s == "root" => AttachTo::Fixed,
        Value::String(s) => AttachTo::Hand(s.strip_prefix("hand")?.parse().ok().filter(|i| *i < 2)?),
        n => AttachTo::Bone(n.as_u64()? as usize),
    };
    let (scale, rot, pos) = Mat4::from_cols_array(&floats::<16>(v.get("local")?)?).to_scale_rotation_translation();
    let parent = Some(parent(v.get("by")?.as_str()?)?);
    Some(Link { parent, local: Place { pos, rot, scale }, socket, active: true })
}
