//! Die Kamera einer einzelnen Einstellung: Fahrt, Flug durch viele Punkte, Fahrt vom Set. Rechnet wie
//! `skald/camera/moves` und `skald/cutscene/shots`.
use super::{
    curve::{pull, smooth, spline, value},
    cut::{Shot, t, text},
    eval::{Film, fov, num, vec},
    rigs,
    set::Set,
};
use crate::viewport::Cam;
use glam::Vec3;
use skald_edit::{Value, json};

/// Das Bild vor einer Einstellung
pub struct Before {
    pub fov: f32,
    pub pic: Option<Film>,
}
/// Eine Einstellung, `x` Sekunden nach ihrem Beginn
pub fn shot(s: &Shot, w: &Set, x: f32, before: &Before) -> Option<Film> {
    let v = &s.values;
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
        return fly(s, w, x, before, f);
    }
    // Eine Kamerafahrt vom Set hat ohne Angabe 40 Grad
    let a = fov(v, "fov", "lens").unwrap_or(if v.get("rig").is_some() { 40.0 } else { before.fov });
    let b = fov(v, "fov_to", "lens_to").unwrap_or(a);
    let (pos, look, own) = match v.get("rig") {
        Some(r) => rigs::at(r, w.point(r, "at", "off")?, w.yaw(text(r, "at")), k)?,
        None => {
            let a = vec(v, "from")?;
            let b = vec(v, "to").unwrap_or(a);
            // Stellen fahren mit, benannte Dinge stehen, wo sie sind
            let at = |key: &str, off: &str| {
                let p = w.point(v, key, off)?;
                Some(if v[key].is_string() { p } else { w.ride(v, p) })
            };
            let l = at("look", "look_off")?;
            let m = at("look_to", "look_to_off").unwrap_or(l);
            (w.ride(v, a.lerp(b, k)), l.lerp(m, k), None)
        }
    };
    f.cam = Cam::looking(pos, look, own.unwrap_or(a + (b - a) * k));
    let ring = w.point(v, "focus", "").filter(|_| v.get("rig").is_none()).map(|p| p.distance(pos));
    f.focus = turned(s, w, x, pos).or(ring).unwrap_or(look.distance(pos));
    Some(f)
}
/// Die beiden Schlüssel um `x`, die `name` nennen, und wie weit es vom ersten zum zweiten ist
fn around<'v>(keys: &[&'v Value], name: &str, x: f32) -> Option<(&'v Value, Option<(&'v Value, f32)>)> {
    let own: Vec<&Value> = keys.iter().copied().filter(|k| k.get(name).is_some()).collect();
    let i = own.partition_point(|k| t(k) <= x).max(1) - 1;
    let a = *own.get(i)?;
    let b = own.get(i + 1).filter(|_| x > t(a));
    Some((a, b.map(|b| (*b, smooth((x - t(a)) / (t(b) - t(a)).max(1e-6))))))
}
/// Flug durch viele Punkte
fn fly(s: &Shot, w: &Set, x: f32, before: &Before, mut f: Film) -> Option<Film> {
    let here = before.pic.as_ref().filter(|_| s.glides()).map(|p| {
        // Vom Bild davor aus. Der Blickpunkt liegt so weit weg wie beim ersten Punkt
        let first = &s.list("key")[0];
        let far = vec(first, "pos").zip(vec(first, "look")).map_or(10.0, |(a, b)| a.distance(b));
        let look = p.cam.pos + p.cam.forward() * far;
        json!({ "t": 0, "pos": p.cam.pos.to_array(), "look": look.to_array(), "fov": p.cam.fov, "roll": p.roll })
    });
    let keys: Vec<&Value> = here.iter().chain(s.list("key")).collect();
    let line = |get: &dyn Fn(&Value) -> Option<f32>, x: f32| {
        let (t, y): (Vec<f32>, Vec<f32>) = keys.iter().filter_map(|k| Some((t(k), get(k)?))).unzip();
        (!t.is_empty()).then(|| spline(&t, &y, x))
    };
    let one = |n: &str| line(&|k| num(k, n), x);
    let three = |n: &str, x: f32| {
        let a = |i: usize| line(&|k| vec(k, n).map(|v| v[i]), x);
        Some(Vec3::new(a(0)?, a(1)?, a(2)?))
    };
    let ride = |p: Vec3| w.ride(&s.values, p);
    // Ein benanntes Ding steht, wo es ist, eine Stelle fährt mit
    let spot = |k: &Value, n: &str, off: &str| {
        let p = w.point(k, n, off)?;
        Some(if k[n].is_string() { p } else { ride(p) })
    };
    let pos = ride(three("pos", x)?);
    let look = if keys.iter().any(|k| k.get("look").is_some_and(|l| l.is_string())) {
        let (a, b) = around(&keys, "look", x)?;
        let p = spot(a, "look", "look_off")?;
        b.and_then(|(b, k)| Some(p.lerp(spot(b, "look", "look_off")?, k))).unwrap_or(p)
    } else {
        ride(three("look", x).or(three("pos", x + 1.0))?)
    };
    f.cam = Cam::looking(pos, look, line(&|k| fov(k, "fov", "lens"), x).unwrap_or(before.fov));
    f.roll = one("roll").unwrap_or(0.0);
    f.aperture = one("aperture").unwrap_or(0.0).max(0.0);
    let far = |k: &Value| num(k, "focus").or_else(|| Some(spot(k, "focus", "focus_off")?.distance(pos)));
    f.focus = if keys.iter().any(|k| k.get("focus").is_some_and(|l| !l.is_number())) {
        let (a, b) = around(&keys, "focus", x)?;
        let p = far(a)?;
        b.and_then(|(b, k)| Some(pull(p, far(b)?, k))).unwrap_or(p)
    } else {
        one("focus").unwrap_or(look.distance(pos))
    };
    f.env = air(&keys, x);
    Some(f)
}
/// `env` an den Punkten eines Flugs
fn air(keys: &[&Value], x: f32) -> Vec<(String, Value)> {
    let mut all: Vec<String> =
        keys.iter().filter_map(|k| k.get("env")?.as_object()).flat_map(|o| o.keys().cloned()).collect();
    all.sort();
    all.dedup();
    let at = |n: String| {
        let own: Vec<Value> =
            keys.iter().filter_map(|k| Some(json!({ "t": t(k), "v": k.get("env")?.get(&n)? }))).collect();
        Some((n, value(&own, "v", x, None)?))
    };
    all.into_iter().filter_map(at).collect()
}
/// Schärfe, die zwischen Zielen wandert
fn turned(s: &Shot, w: &Set, x: f32, pos: Vec3) -> Option<f32> {
    let l = s.list("focus_pull");
    let turn = |k: &Value| num(k, "time").unwrap_or(0.8);
    let i = l.iter().skip(1).take_while(|k| x >= t(k) - turn(k)).count();
    let far = |i: usize| Some(w.point(l.get(i)?, "at", "")?.distance(pos));
    if i == 0 {
        return far(0);
    }
    let secs = turn(&l[i]);
    Some(pull(far(i - 1)?, far(i)?, smooth((x - (t(&l[i]) - secs)) / secs.max(1e-3))))
}
