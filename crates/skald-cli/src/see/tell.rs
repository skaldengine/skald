//! Den Inhalt eines Bildes in Worte fassen: was zu sehen ist, das Größte zuerst, wo es liegt, wie es beleuchtet ist.
use super::{
    hidden::hidden,
    name::{label, look, named},
    scan::{Scan, Thing},
    space::Space,
};
use serde_json::{Map, Value, json};
use skald_core::world::{Entity, World};
use std::collections::BTreeMap;

/// Kleiner als dieser Anteil des Bildes zählt ein Ding nur noch in der Summe
const SMALL: f32 = 0.0005;

pub fn r1(v: f32) -> f64 {
    (v as f64 * 10.0).round() / 10.0
}
pub fn percent(v: f32) -> f64 {
    r1(v * 100.0)
}

/// Dinge im Bild als Zeilen, wichtigste zuerst. Namenlose mit demselben Modell stehen zusammen.
pub fn visible(s: &Scan, space: &Space, w: &World) -> Vec<Value> {
    let mut groups: BTreeMap<&str, Vec<(&Entity, &Thing)>> = BTreeMap::new();
    let mut rows: Vec<(f32, Value)> = vec![];
    for (id, t) in &s.things {
        let Some(e) = w.get(*id) else { continue };
        if !named(e) { groups.entry(look(e)).or_default().push((e, t)) } else { rows.push(one(s, space, w, e, t)) }
    }
    for (model, g) in groups {
        if let [(e, t)] = g[..] {
            rows.push(one(s, space, w, e, t));
            continue;
        }
        let px: u32 = g.iter().map(|g| g.1.px).sum();
        let sum = |f: &dyn Fn(&Thing) -> f32| g.iter().map(|g| f(g.1) * g.1.px as f32).sum::<f32>() / px as f32;
        let (e, near) = g.iter().min_by(|a, b| a.1.near.total_cmp(&b.1.near)).unwrap();
        let share = s.share(px);
        let row = json!({
            "id": model, "count": g.len(), "percent": percent(share), "nearest": label(w, e), "at": near.at(s),
            "dist": r1(near.near), "sun": lit(sum(&|t| t.sun), w), "brightness": sum(&|t| t.light()).round(),
        });
        rows.push((share, row));
    }
    // Figuren und Benanntes sind wichtiger, als ihre Größe im Bild sagt
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    rows.into_iter().filter(|r| r.0 > SMALL).map(|r| r.1).collect()
}
fn one(s: &Scan, space: &Space, w: &World, e: &Entity, t: &Thing) -> (f32, Value) {
    let share = s.share(t.px);
    let mut j = json!({
        "id": label(w, e), "percent": percent(share), "at": t.at(s), "dist": r1(t.near), "sun": lit(t.sun, w),
        "brightness": t.light().round(),
    });
    if named(e) && !look(e).is_empty() && look(e) != e.name {
        j[if e.model.is_empty() { "sprite" } else { "model" }] = look(e).into();
    }
    let land = space.body(e.id).is_some_and(|i| space.bodies[i].land());
    if !land && (e.char.is_some() || named(e)) {
        j["contrast"] = s.contrast(e.id).map_or(Value::Null, |c| c.round().into());
    }
    if share > SMALL
        && !land
        && let Some(h) = hidden(s, space, w, e).filter(|h| h.share > 0.1)
    {
        j["hidden_percent"] = percent(h.share).round().into();
        j["hidden_by"] = h.by.and_then(|b| w.get(b)).map(|b| label(w, b)).into();
    }
    if let Some((k, by)) = s.flat.as_ref().and_then(|f| f.hidden(e.id, t.px)).filter(|h| share > SMALL && h.0 > 0.1) {
        j["hidden_percent"] = percent(k).round().into();
        j["hidden_by"] = by.and_then(|b| w.get(b)).map(|b| label(w, b)).into();
    }
    let weight = if e.char.is_some() {
        8.0
    } else if !named(e) {
        1.0
    } else {
        2.0
    };
    (share * weight, j)
}
/// Eine Zeile als kurzer Satz: `hero: 3.1 % center, 7.2 m, bright 34, contrast 21, sun partly, 30 % hidden by rock`
pub fn short(row: &Value) -> Value {
    let Some(r) = row.as_object() else { return row.clone() };
    let word =
        |k: &str| r.get(k).filter(|v| !v.is_null()).map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string));
    let mut out = word("id").unwrap_or_default();
    let mut say = |k: &str, f: &dyn Fn(String) -> String| {
        if let Some(v) = word(k) {
            out += &f(v);
        }
    };
    say("count", &|v| format!(" x{v}"));
    say("percent", &|v| format!(": {v} %"));
    say("at", &|v| format!(" {v}"));
    say("radius", &|v| format!("radius {v} m"));
    say("pos", &|v| format!(" at {v}"));
    say("dist", &|v| format!(", {v} m"));
    say("side", &|v| format!(" {v}"));
    say("nearest", &|v| format!(" ({v})"));
    say("brightness", &|v| format!(", bright {v}"));
    say("contrast", &|v| format!(", contrast {v}"));
    say("sun", &|v| format!(", sun {v}"));
    say("hidden_percent", &|v| format!(", {v} % hidden"));
    say("hidden_by", &|v| format!(" by {v}"));
    say("by", &|v| format!(" behind {v}"));
    say("strength", &|v| format!(", strength {v}"));
    out.trim().into()
}
/// Alle Listen der Antwort in kurze Zeilen fassen
pub fn shorten(out: &mut Map<String, Value>) {
    for v in out.values_mut() {
        match v {
            Value::Object(o) => shorten(o),
            Value::Array(l) if l.iter().all(|r| r.is_object()) => l.iter_mut().for_each(|r| *r = short(r)),
            _ => {}
        }
    }
}
/// Ganze Zahlen ohne `.0`
pub fn whole(v: &mut Value) {
    match v {
        Value::Object(o) => o.values_mut().for_each(whole),
        Value::Array(l) => l.iter_mut().for_each(whole),
        Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|f| n.is_f64() && f.fract() == 0.0 && f.abs() < 1e9) {
                *v = (f as i64).into();
            }
        }
        _ => {}
    }
}
/// Sonnenlicht in einem Wort. Ohne Sonne bleibt das Feld leer.
fn lit(sun: f32, w: &World) -> Value {
    match sun {
        _ if w.is_flat() || w.scene.env.sun_strength <= 0.0 => Value::Null,
        s if s > 0.7 => "full".into(),
        s if s > 0.15 => "partly".into(),
        _ => "shade".into(),
    }
}
/// Benanntes, das vor der Kamera liegt und doch nicht zu sehen ist
pub fn covered(s: &Scan, space: &Space, w: &World) -> Vec<Value> {
    let wanted = |e: &&Entity| (named(e) || e.char.is_some()) && e.visible && !e.model.is_empty();
    let unseen = |e: &&Entity| s.things.get(&e.id).is_none_or(|t| s.share(t.px) <= SMALL);
    let mut rows: Vec<_> = w
        .entities
        .iter()
        .filter(wanted)
        .filter(unseen)
        .filter_map(|e| Some((e, hidden(s, space, w, e).filter(|h| h.share > 0.5)?)))
        .map(|(e, h)| {
            (
                e.pos.distance(s.seen.cam),
                json!({"id": label(w, e), "by": h.by.and_then(|b| w.get(b)).map(|b| label(w, b))}),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|r| r.1).collect()
}
/// Helligkeit des ganzen Bildes: Mittel und die Anteile, in denen nichts mehr zu erkennen ist
pub fn tone(s: &Scan) -> Value {
    let (mut sum, mut dark, mut burnt, mut n) = (0.0f64, 0u32, 0u32, 0u32);
    for y in (0..s.seen.h).step_by(2) {
        for x in (0..s.seen.w).step_by(2) {
            let l = s.lab(x, y)[0];
            (sum, n) = (sum + l as f64, n + 1);
            dark += (l < 3.0) as u32;
            burnt += (l > 98.0) as u32;
        }
    }
    let part = |k: u32| percent(k as f32 / n as f32);
    json!({"brightness": (sum / n as f64).round(), "black_percent": part(dark), "white_percent": part(burnt)})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rows_become_short_sentences() {
        let mut v = json!({"visible": [{"id": "hero", "percent": 3.0, "at": "center", "dist": 7.2, "sun": null,
            "brightness": 34.0, "contrast": 21.0, "hidden_percent": 30.0, "hidden_by": "rock"}],
            "around": {"empty": [{"radius": 4.0, "pos": [1.0, 0.0, 2.5], "side": "left", "dist": 6.0}], "area": 3.0}});
        whole(&mut v);
        shorten(v.as_object_mut().unwrap());
        assert_eq!(v["visible"][0], "hero: 3 % center, 7.2 m, bright 34, contrast 21, 30 % hidden by rock");
        assert_eq!(v["around"]["empty"][0], "radius 4 m at [1,0,2.5], 6 m left");
    }
}
