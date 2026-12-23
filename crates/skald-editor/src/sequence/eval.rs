//! Was die Kamera zu einem Zeitpunkt zeigt, ohne das Spiel laufen zu lassen. Rechnet wie `skald/cutscene`; Figuren
//! stehen dabei, wo sie in der Szene stehen, und eine Handkamera wackelt nicht.
use super::{
    curve::{smooth, spline, value},
    cut::{Cut, Shot, t, text},
    rigs,
};
use crate::{pose, viewport::Cam};
use glam::Vec3;
use skald_core::world::World;
use skald_edit::{Value, json};
use skald_render::{Lens, View};

/// Ein Bild der Zwischenszene
#[derive(Clone, PartialEq, Debug)]
pub struct Film {
    pub cam: Cam,
    pub roll: f32,
    pub aperture: f32,
    pub focus: f32,
    pub fade: f32,
    pub lens: Option<Lens>,
    pub env: Vec<(String, Value)>,
}
impl Film {
    pub fn apply(&self, v: &mut View) {
        let c = &mut v.cam;
        (c.roll, c.aperture, c.focus, v.fade) = (self.roll, self.aperture, self.focus, self.fade);
        c.lens = self.lens.unwrap_or(c.lens);
        if self.env.is_empty() {
            return;
        }
        let mut e = serde_json::to_value(&v.env).unwrap_or_default();
        self.env.iter().for_each(|(k, x)| e[k] = x.clone());
        if let Ok(e) = serde_json::from_value(e) {
            v.env = e;
        }
    }
}
pub fn num(v: &Value, key: &str) -> Option<f32> {
    v.get(key).and_then(|x| x.as_f64()).map(|x| x as f32)
}
pub fn vec(v: &Value, key: &str) -> Option<Vec3> {
    v.get(key).and_then(pose::vec3)
}
/// Brennweite eines Vollformats in Millimetern als senkrechter Bildwinkel
fn lens(mm: f32) -> f32 {
    2.0 * (12.0 / mm.max(1.0)).atan().to_degrees()
}
/// `"name"`, `"name:knochen"` oder eine Stelle
pub fn point(w: &World, v: &Value, key: &str, off: &str) -> Option<Vec3> {
    let p = v.get(key)?;
    let Some(name) = p.as_str() else { return pose::vec3(p) };
    let (name, bone) = name.split_once(':').unwrap_or((name, ""));
    let e = w.get(w.find(name)?)?;
    let bone = Some(bone).filter(|b| !b.is_empty());
    let at = bone.and_then(|b| e.char.as_ref()?.anim.bone_pos(b)).unwrap_or(e.pos);
    Some(at + vec(v, off).unwrap_or(Vec3::ZERO))
}

/// `fov`: Bildwinkel der Kamera, bevor die Szene beginnt
pub fn film(c: &Cut, w: &World, time: f32, fov: f32) -> Option<Film> {
    let i = c.at(time)?;
    let mut before = fov;
    for s in &c.shots[..i] {
        before = shot(s, w, s.secs, before).map_or(before, |f| f.cam.fov);
    }
    let s = &c.shots[i];
    let local = (time - s.start).max(0.0);
    let mut f = shot(s, w, local.min(s.secs), before)?;
    if let Some(n) = num(&s.values, "fade_in").filter(|n| *n > 0.0) {
        f.fade = smooth(local / n);
    }
    if s.tail > 0.0 && local > s.secs {
        f.fade = 1.0 - smooth((local - s.secs) / s.tail);
    }
    for k in c.tracks.iter().filter(|k| k.start <= time) {
        let x = time - k.start;
        match k.kind.as_str() {
            "fade" => {
                f.fade = value(&k.keys, "value", x, Some(&json!(1))).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32
            }
            "env" => {
                let env = serde_json::to_value(&w.scene.env).unwrap_or_default();
                for n in names(&k.keys) {
                    if let Some(v) = value(&k.keys, &n, x, env.get(&n)) {
                        f.env.push((n, v));
                    }
                }
            }
            _ => {}
        }
    }
    Some(f)
}
/// Alle Werte, die in Schlüsseln einer Spur vorkommen
pub fn names(keys: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = keys.iter().filter_map(|k| k.as_object()).flat_map(|o| o.keys().cloned()).collect();
    v.retain(|n| n != "t" && n != "ease");
    v.sort();
    v.dedup();
    v
}
/// Eine Einstellung, `x` Sekunden nach ihrem Beginn
fn shot(s: &Shot, w: &World, x: f32, before: f32) -> Option<Film> {
    let v = &s.values;
    let fov = num(v, "fov").or(num(v, "lens").map(lens)).unwrap_or(before);
    let fov_to = num(v, "fov_to").or(num(v, "lens_to").map(lens)).unwrap_or(fov);
    let k =
        if v.get("linear").is_some_and(|l| l == true) { x / s.secs.max(1e-3) } else { smooth(x / s.secs.max(1e-3)) };
    let mut f = Film {
        cam: Cam::default(),
        roll: num(v, "roll").unwrap_or(0.0),
        aperture: num(v, "aperture").unwrap_or(0.0),
        focus: 0.0,
        fade: 1.0,
        lens: v.get("blur").and_then(|b| serde_json::from_value(b.clone()).ok()),
        env: vec![],
    };
    if s.flies() {
        return fly(s, x, before, f);
    }
    let (pos, look, angle) = match v.get("rig") {
        Some(r) => {
            let (pos, look, own) = rigs::at(r, point(w, r, "at", "off")?, yaw(w, text(r, "at")), k)?;
            // Eine Kamerafahrt vom Set hat ohne Angabe 40 Grad
            let own_fov = |n| num(v, n).is_some() || num(v, if n == "fov" { "lens" } else { "lens_to" }).is_some();
            let a = if own_fov("fov") { fov } else { 40.0 };
            let b = if own_fov("fov_to") { fov_to } else { a };
            (pos, look, own.unwrap_or(a + (b - a) * k))
        }
        None => {
            let a = vec(v, "from")?;
            let b = vec(v, "to").unwrap_or(a);
            let l = point(w, v, "look", "look_off")?;
            let m = point(w, v, "look_to", "look_to_off").unwrap_or(l);
            (a.lerp(b, k), l.lerp(m, k), fov + (fov_to - fov) * k)
        }
    };
    f.cam = Cam::looking(pos, look, angle);
    let sharp =
        pull(s, w, x, pos).or(point(w, v, "focus", "").filter(|_| v.get("rig").is_none()).map(|p| p.distance(pos)));
    f.focus = sharp.unwrap_or(look.distance(pos));
    Some(f)
}
fn yaw(w: &World, name: &str) -> f32 {
    let name = name.split(':').next().unwrap_or_default();
    let Some(e) = w.find(name).and_then(|i| w.get(i)) else { return 0.0 };
    let f = e.rot * Vec3::NEG_Z;
    e.char.as_ref().map_or((-f.x).atan2(-f.z).to_degrees(), |c| c.yaw)
}
/// Flug durch viele Punkte
fn fly(s: &Shot, x: f32, before: f32, mut f: Film) -> Option<Film> {
    let keys = s.list("key");
    let line = |get: &dyn Fn(&Value) -> Option<f32>, x: f32| {
        let (t, y): (Vec<f32>, Vec<f32>) = keys.iter().filter_map(|k| Some((t(k), get(k)?))).unzip();
        (!t.is_empty()).then(|| spline(&t, &y, x))
    };
    let one = |n: &str| line(&|k| num(k, n), x);
    let three = |n: &str, x: f32| {
        let a = |i: usize| line(&|k| vec(k, n).map(|v| v[i]), x);
        Some(Vec3::new(a(0)?, a(1)?, a(2)?))
    };
    let pos = three("pos", x)?;
    let look = three("look", x).or(three("pos", x + 1.0))?;
    f.cam = Cam::looking(pos, look, one("fov").unwrap_or(before));
    f.roll = one("roll").unwrap_or(0.0);
    f.aperture = one("aperture").unwrap_or(0.0).max(0.0);
    f.focus = one("focus").unwrap_or(look.distance(pos));
    let mut all: Vec<String> =
        keys.iter().filter_map(|k| k.get("env")?.as_object()).flat_map(|o| o.keys().cloned()).collect();
    all.sort();
    all.dedup();
    for n in all {
        let own: Vec<Value> =
            keys.iter().filter_map(|k| Some(json!({ "t": t(k), "v": k.get("env")?.get(&n)? }))).collect();
        if let Some(v) = value(&own, "v", x, None) {
            f.env.push((n, v));
        }
    }
    Some(f)
}
/// Schärfe, die zwischen Zielen wandert
fn pull(s: &Shot, w: &World, x: f32, pos: Vec3) -> Option<f32> {
    let l = s.list("focus_pull");
    let turn = |k: &Value| num(k, "time").unwrap_or(0.8);
    let i = l.iter().skip(1).take_while(|k| x >= t(k) - turn(k)).count();
    let far = |i: usize| Some(point(w, l.get(i)?, "at", "")?.distance(pos).max(0.01));
    if i == 0 {
        return far(0);
    }
    let secs = turn(&l[i]);
    let k = smooth((x - (t(&l[i]) - secs)) / secs.max(1e-3));
    // Schärferinge drehen nach dem Kehrwert der Entfernung
    let (a, b) = (1.0 / far(i - 1)?, 1.0 / far(i)?);
    Some(1.0 / (a + (b - a) * k))
}
/// Weg der Kamera durch eine Einstellung, für die Linie im Bild
pub fn path(s: &Shot, w: &World, n: usize) -> Vec<(Vec3, Vec3)> {
    let at = |i: usize| shot(s, w, s.secs * i as f32 / n as f32, 50.0).map(|f| (f.cam.pos, f.cam.pivot()));
    (0..=n).filter_map(at).collect()
}
