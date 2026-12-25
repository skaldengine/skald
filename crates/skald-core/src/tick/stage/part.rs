//! Wie etwas in einer Zwischenszene dasteht, und was dafür ein Bild lang anders ist.
use crate::{
    scene::{FireDesc, LightDesc},
    world::{Entity, Link, Look, World},
};
use glam::{Quat, Vec3};
use serde_json::{Value, json};

/// Eine Aufnahme auf der Zeitachse
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Act {
    pub name: String,
    /// Sekunde der Zwischenszene, in der sie begann: Daran ist zu erkennen, ob es noch dieselbe ist
    pub since: f32,
    /// So weit ist sie inzwischen
    pub t: f32,
    pub fade: f32,
    pub speed: f32,
    pub hold: bool,
}
/// Woran ein Ding hängt
#[derive(Clone, Debug, PartialEq)]
pub struct Hang {
    pub on: u32,
    /// Leer = am Ding selbst
    pub bone: String,
    pub at: Vec3,
    /// Drehen, neigen, rollen in Grad
    pub tilt: Vec3,
}
/// So steht ein Ding zu einem Zeitpunkt da. `None` heißt: wie in der Szene
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Staged {
    pub id: u32,
    pub pos: Option<Vec3>,
    /// So schnell geht eine Figur gerade
    pub vel: Vec3,
    pub yaw: Option<f32>,
    pub rot: Option<[f32; 3]>,
    pub size: Option<f32>,
    pub visible: Option<bool>,
    pub clip: Option<Act>,
    pub gesture: Option<Act>,
    pub base: Option<String>,
    /// Ein Ding oder eine Stelle
    pub look: Option<Result<u32, Vec3>>,
    pub mood: Option<(String, f32)>,
    pub hang: Option<Hang>,
    /// Aussehen und Licht: `snow`, `power`, `color`, …
    pub values: Vec<(String, Value)>,
}
/// Schritte bis zum gezeigten Augenblick: Sekunden seit dem davor und wie dann alles steht
pub type Steps = Vec<(f32, Vec<Staged>)>;

/// Was ein Bild lang anders ist
pub(super) struct Was {
    pub id: u32,
    at: (Vec3, Quat, Vec3),
    yaw: f32,
    visible: bool,
    glow: f32,
    snow: f32,
    wet: (f32, [f32; 2]),
    tint: [f32; 4],
    dirt: (f32, [f32; 3]),
    dissolve: f32,
    light: Option<LightDesc>,
    fire: Option<FireDesc>,
    link: Link,
    look: Look,
}
impl Was {
    pub fn of(e: &Entity, link: Link) -> Self {
        Self {
            id: e.id,
            at: (e.pos, e.rot, e.scale),
            yaw: e.char.as_ref().map_or(0.0, |c| c.yaw),
            visible: e.visible,
            glow: e.glow,
            snow: e.snow,
            wet: (e.wet, e.soak),
            tint: e.tint,
            dirt: (e.dirt, e.dirt_color),
            dissolve: e.dissolve,
            light: e.light.clone(),
            fire: e.fire.clone(),
            link,
            look: e.char.as_ref().map_or(Look::None, |c| c.look.clone()),
        }
    }
    pub fn rehang(&self, w: &mut World) {
        if w.tree.link(self.id) == self.link {
            return;
        }
        match self.link.parent {
            None => w.let_go(self.id),
            up => {
                if let Err(e) = w.hang_below(self.id, up, self.link.local, self.link.socket) {
                    log::debug!("{e:#}");
                }
            }
        }
    }
    pub fn back(self, e: &mut Entity) {
        (e.pos, e.rot, e.scale) = self.at;
        (e.visible, e.glow, e.snow, e.tint, e.dissolve) =
            (self.visible, self.glow, self.snow, self.tint, self.dissolve);
        (e.wet, e.soak) = self.wet;
        (e.dirt, e.dirt_color) = self.dirt;
        (e.light, e.fire) = (self.light, self.fire);
        if let Some(c) = &mut e.char {
            (c.yaw, c.look, c.want, c.vel) = (self.yaw, self.look, Vec3::ZERO, Vec3::ZERO);
        }
    }
}
/// Ein Wert des Aussehens oder des Lichts
pub(super) fn dress(e: &mut Entity, name: &str, v: &Value) {
    let one = v.as_f64().unwrap_or(0.0) as f32;
    let three = || serde_json::from_value::<[f32; 3]>(v.clone()).unwrap_or([1.0; 3]);
    match name {
        "glow" => e.glow = one,
        "snow" => e.snow = one,
        "dissolve" => e.dissolve = one,
        "dirt" => e.dirt = one.clamp(0.0, 1.0),
        "wet" => (e.wet, e.soak) = (0.0, [one, if one > 0.0 { 99.0 } else { 0.0 }]),
        "tint" => e.tint = serde_json::from_value(v.clone()).unwrap_or(e.tint),
        "dirt_color" => e.dirt_color = three(),
        "fire" => e.fire.get_or_insert_with(Default::default).power = one,
        "fire_tint" => e.fire.get_or_insert_with(Default::default).tint = three(),
        _ => {
            let mut l = serde_json::to_value(e.light.clone().unwrap_or_default()).unwrap_or(json!({}));
            l[name] = v.clone();
            // Ein unbekannter Name ist hier kein Fehler, den meldet `skald check`
            e.light = serde_json::from_value(l).ok().or(e.light.take());
        }
    }
}
