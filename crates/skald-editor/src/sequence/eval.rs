//! Was die Kamera zu einem Zeitpunkt zeigt, ohne das Spiel laufen zu lassen. Rechnet wie `skald/cutscene`, nur wackelt
//! eine Handkamera nicht, und Verzweigungen (`when`, `go`) gelten nicht: Hier folgt jede Einstellung auf die davor.
use super::{
    camera::{Before, shot},
    curve::{pull, smooth, value},
    cut::{Cut, Shot, Track, t},
    set::Set,
};
use crate::{pose, viewport::Cam};
use glam::Vec3;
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
/// Zwei Bilder ineinander. Der Blick schwenkt gleichmäßig, auch wenn die Ziele verschieden weit weg sind
fn mix(a: &Film, b: Film, q: f32) -> Film {
    let (c, d) = (&a.cam, &b.cam);
    let (aim, to) = (c.pos + c.forward() * d.dist, d.pivot());
    let l = |a: f32, b: f32| a + (b - a) * q;
    Film {
        cam: Cam::looking(c.pos.lerp(d.pos, q), aim.lerp(to, q), l(c.fov, d.fov)),
        roll: l(a.roll, b.roll),
        aperture: l(a.aperture, b.aperture),
        focus: pull(a.focus, b.focus, q),
        ..b
    }
}
/// Bildwinkel, als solcher oder als Brennweite angegeben
pub fn fov(v: &Value, fov: &str, mm: &str) -> Option<f32> {
    num(v, fov).or(num(v, mm).map(lens))
}
/// Brennweite eines Vollformats in Millimetern als senkrechter Bildwinkel
pub fn lens(mm: f32) -> f32 {
    2.0 * (12.0 / mm.max(1.0)).atan().to_degrees()
}
/// Sekunden, in denen eine Einstellung weich aus der davor kommt
fn blend(s: &Shot) -> Option<f32> {
    num(&s.values, "blend").filter(|b| *b > 0.0)
}
/// `fov`: Bildwinkel der Kamera, bevor die Szene beginnt
pub fn film(c: &Cut, w: &Set, time: f32, fov: f32) -> Option<Film> {
    let i = c.at(time)?;
    let s = &c.shots[i];
    let local = (time - s.start).max(0.0);
    let (mut before, mut old) = (Before { fov, pic: None }, None);
    for (n, s) in c.shots[..i].iter().enumerate() {
        if n + 1 == i && blend(&c.shots[i]).is_some_and(|b| local < b) {
            // Die vorige Kamera fährt dabei weiter
            old = shot(s, w, s.secs + local, &before);
        }
        let pic = shot(s, w, s.secs, &before);
        before = Before { fov: pic.as_ref().map_or(before.fov, |f| f.cam.fov), pic };
    }
    let mut f = shot(s, w, local.min(s.secs), &before)?;
    if let (Some(a), Some(b)) = (&old, blend(s).filter(|_| !s.glides())) {
        f = mix(a, f, smooth(local / b));
    }
    if let Some(n) = num(&s.values, "fade_in").filter(|n| *n > 0.0) {
        f.fade = smooth(local / n);
    }
    if s.tail > 0.0 && local > s.secs {
        f.fade = 1.0 - smooth((local - s.secs) / s.tail);
    }
    for k in c.tracks.iter().filter(|k| k.start <= time) {
        let x = time - k.start;
        match k.kind.as_str() {
            // Gehört sie zu einer Einstellung, endet sie mit ihr
            "camera" if k.shot.as_ref().is_none_or(|n| *n == s.name) => over(k, w, x, &mut f),
            "fade" => {
                f.fade = value(&k.keys, "value", x, Some(&json!(1))).and_then(|v| v.as_f64()).unwrap_or(1.0) as f32
            }
            "env" => {
                let env = serde_json::to_value(&w.w.scene.env).unwrap_or_default();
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
/// Spur der Kamera: Was über dem Bild der Einstellung liegt, wie in `skald/cutscene/lens`
fn over(k: &Track, w: &Set, x: f32, f: &mut Film) {
    // Brennweiten werden als Winkel überblendet
    let mut keys = k.keys.clone();
    for v in &mut keys {
        if let Some(a) = num(v, "lens").map(lens) {
            v["fov"] = json!(a);
        }
    }
    let one = |n: &str, now: f32| value(&keys, n, x, Some(&json!(now))).and_then(|v| v.as_f64()).map(|v| v as f32);
    let o = value(&keys, "offset", x, Some(&json!([0, 0, 0]))).and_then(|v| pose::vec3(&v)).unwrap_or(Vec3::ZERO);
    let c = &mut f.cam;
    c.fov = one("fov", c.fov).unwrap_or(c.fov);
    c.pos += c.right() * o.x + Vec3::Y * o.y - c.forward() * o.z;
    f.roll += one("roll", 0.0).unwrap_or(0.0);
    f.aperture = one("aperture", f.aperture).unwrap_or(f.aperture);
    let pos = f.cam.pos;
    let far = |v: &Value| num(v, "focus").or_else(|| Some(w.point(v, "focus", "")?.distance(pos)));
    let own: Vec<&Value> = keys.iter().filter(|k| k.get("focus").is_some()).collect();
    let n = own.partition_point(|k| t(k) <= x);
    let plain = own.iter().all(|k| num(k, "focus").is_some());
    f.focus = match (n.checked_sub(1).map(|i| own[i]), own.get(n)) {
        _ if plain => one("focus", f.focus).unwrap_or(f.focus),
        (Some(a), None) => far(a).unwrap_or(f.focus),
        (Some(a), Some(b)) => {
            let k = super::curve::pace(b, (x - t(a)) / (t(b) - t(a)).max(1e-6));
            far(a).zip(far(b)).map_or(f.focus, |(a, b)| pull(a, b, k))
        }
        _ => f.focus,
    };
}
/// Alle Werte, die in Schlüsseln einer Spur vorkommen
pub fn names(keys: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = keys.iter().filter_map(|k| k.as_object()).flat_map(|o| o.keys().cloned()).collect();
    v.retain(|n| n != "t" && n != "ease");
    v.sort();
    v.dedup();
    v
}
/// Weg der Kamera durch eine Einstellung, für die Linie im Bild
pub fn path(s: &Shot, w: &Set, n: usize) -> Vec<Vec3> {
    let before = Before { fov: 50.0, pic: None };
    let at = |i: usize| shot(s, w, s.secs * i as f32 / n as f32, &before).map(|f| f.cam.pos);
    (0..=n).filter_map(at).collect()
}
