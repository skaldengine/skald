//! `set`: einen Wert im laufenden Spiel zeigen oder ändern, ohne eine Datei anzufassen.
use super::{
    Command,
    args::{Args, Kind::*, may, must},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use skald_gpu::{EXTRAS, extra};

pub const SET: Command = Command::new(
    "set",
    "Change a value in the running game without a file. Without value: show it. Keys: env.*, sky.*, effect.<name>.*, effect.<name>.<emitter>.*, \
     weather.state/wet/puddles/snow_depth, quality.*, feature.<name> (see skald doctor), material.<name>.*, \
     canvas.*, layer.<name>.*, \
     <entity>.pos/yaw/scale/tint/glow/snow/dirt/visible/dissolve, <entity>.shade.<value>, time.scale",
    &[must("key", Text, "Key"), may("value", Text, "New value: 0.5, true, 1;0.8;0.5")],
    show_or_set,
);

fn show_or_set(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let key = a.need_text("key")?;
    let v = a.get("value").map(|v| v.as_str().map_or_else(|| v.clone(), parse));
    let old = set(d, s, key, v.clone())?;
    let note = "Lasts only until the file is loaded again. Write it into the file to keep it.";
    Ok(match v {
        Some(v) => json!({"key": key, "old": old, "new": v, "note": note}),
        None => json!({"key": key, "value": old}),
    })
}

const FLAT: &str = "this scene is not 2D, it has no [canvas]";

/// Wert lesen und wahlweise setzen. Rückgabe: alter Wert.
pub fn set(d: &mut Dev, s: &mut Session, key: &str, new: Option<Value>) -> Result<Value> {
    let p: Vec<&str> = key.split('.').collect();
    match p[0] {
        "env" if p.len() >= 2 => env(s, key, &p[1..], new),
        "sky" if p.len() == 2 => sky(s, key, p[1], new),
        "weather" if p.len() == 2 => weather(s, p[1], new),
        "quality" if p.len() == 2 => quality(s, key, p[1], new),
        "canvas" if p.len() >= 2 => canvas(s, key, &p[1..], new),
        "layer" if p.len() == 3 => layer(s, key, p[1], p[2], new),
        "feature" if p.len() == 2 => feature(s, p[1], new),
        "material" if p.len() >= 3 => material(d, s, key, p[1], &p[2..], new),
        "effect" if p.len() >= 3 => effect(s, key, p[1], &p[2..], new),
        "time" if key == "time.scale" => time_scale(s, new),
        name if p.len() == 2 => entity(s, key, name, p[1], new),
        name if p.len() == 3 && p[1] == "shade" => shade(s, key, name, p[2], new),
        _ => bail!(
            "'{key}': expected env.<value>, sky.<value>, weather.<value>, quality.<value>, material.<name>.<value>, \
             effect.<name>.<emitter>.<value>, canvas.<value>, layer.<name>.<value>, <entity>.<value> or time.scale"
        ),
    }
}
/// `path`: `fog` oder tiefer, `grade.temperature`
fn env(s: &mut Session, key: &str, path: &[&str], new: Option<Value>) -> Result<Value> {
    let mut j = serde_json::to_value(&s.e.game.world.borrow().scene.env)?;
    let old = dig(&mut j, path, None, key)?;
    if let Some(v) = new {
        s.e.game.eval(&format!("world:env_pin(\"{}\", {})", path.join("."), lua(&v, false)))?;
    }
    Ok(old)
}
fn sky(s: &mut Session, key: &str, field: &str, new: Option<Value>) -> Result<Value> {
    let old = dig(&mut s.e.game.world.borrow().sky_json()?, &[field], None, key)?;
    if let Some(v) = new {
        s.e.game.eval(&format!("world.sky.{field} = {}", lua(&v, false)))?;
    }
    Ok(old)
}
/// Eine neue Lage gilt sofort, ohne Übergang
fn weather(s: &mut Session, field: &str, new: Option<Value>) -> Result<Value> {
    let old = s.e.game.eval(&format!("return world.weather.{field}"))?;
    if let Some(v) = new {
        let state = field == "state";
        let code = if state { format!("world.weather:set({v}, 0)") } else { format!("world.weather.{field} = {v}") };
        s.e.game.eval(&code)?;
    }
    Ok(parse(&old))
}
fn quality(s: &mut Session, key: &str, field: &str, new: Option<Value>) -> Result<Value> {
    let mut j = serde_json::to_value(s.e.r.quality)?;
    let set = new.is_some();
    let old = dig(&mut j, &[field], new, key)?;
    if set {
        s.e.r.quality = serde_json::from_value(j).with_context(|| key.to_string())?;
        s.auto_scale &= field != "scale";
    }
    Ok(old)
}
/// Aus `[canvas]` einer 2D-Szene, auch tiefer: `look.bloom`
fn canvas(s: &mut Session, key: &str, path: &[&str], new: Option<Value>) -> Result<Value> {
    let mut j = serde_json::to_value(&s.e.game.world.borrow().flat.as_ref().context(FLAT)?.desc.canvas)?;
    let set = new.is_some();
    let old = dig(&mut j, path, new, key)?;
    if set {
        s.e.game.eval(&format!("canvas:set{{ {} = {} }}", path[0], lua(&j[path[0]], false)))?;
    }
    Ok(old)
}
fn layer(s: &mut Session, key: &str, name: &str, field: &str, new: Option<Value>) -> Result<Value> {
    let old = {
        let w = s.e.game.world.borrow();
        let all = &w.flat.as_ref().context(FLAT)?.desc.layers;
        let have = || all.iter().map(|l| &l.name[..]).collect::<Vec<_>>().join(", ");
        let l = all.iter().find(|l| l.name == name);
        let l = l.with_context(|| format!("{key}: there is no layer '{name}'. Available: {}", have()))?;
        dig(&mut serde_json::to_value(l)?, &[field], None, key)?
    };
    if let Some(v) = new {
        s.e.game.eval(&format!("canvas:layer({name:?}, {{ {field} = {} }})", lua(&v, false)))?;
    }
    Ok(old)
}
/// Weg der Grafikkarte ein- oder ausschalten, siehe `EXTRAS`
fn feature(s: &mut Session, name: &str, new: Option<Value>) -> Result<Value> {
    let names = || EXTRAS.iter().map(|e| e.name).collect::<Vec<_>>().join(", ");
    let x = extra(name).with_context(|| format!("'{name}' is not a feature. Available: {}", names()))?;
    let (has, was) = (s.e.gpu.extras.has(x.id), s.e.gpu.extras.on(x.id));
    if let Some(v) = new {
        let on = v.as_bool().with_context(|| format!("feature.{name}: expected true or false"))?;
        if on && !has {
            bail!("feature.{name}: this graphics card lacks it, or it was not set up. It needs {}", x.needs);
        }
        s.e.gpu.extras.switch(x.id, on);
    }
    Ok(json!(was))
}
fn material(d: &mut Dev, s: &mut Session, key: &str, name: &str, path: &[&str], new: Option<Value>) -> Result<Value> {
    let mut mats = d.mats.clone();
    let have = mats.iter().map(|m| m.0.clone()).collect::<Vec<_>>().join(", ");
    let m = mats
        .iter_mut()
        .find(|m| m.0 == name)
        .with_context(|| format!("Material '{name}' does not exist. Available: {have}"))?;
    let mut j = serde_json::to_value(&m.1)?;
    if m.1.shader.is_some() {
        j["values"] = serde_json::to_value(s.e.r.res.shade_of(&m.1))?;
    }
    let set = new.is_some();
    let old = dig(&mut j, path, new, key)?;
    if set {
        m.1 = serde_json::from_value(j).with_context(|| key.to_string())?;
        s.e.use_materials(&mats)?;
        d.mats = mats;
    }
    Ok(old)
}
/// `effect.torch.embers.rate`: Die Quelle wird mit ihrem Namen genannt, `effect.torch.light.power` geht auch
fn effect(s: &mut Session, key: &str, name: &str, path: &[&str], new: Option<Value>) -> Result<Value> {
    let mut w = s.e.game.world.borrow_mut();
    let mut j = serde_json::to_value(&**w.effects.get(name)?)?;
    let set = new.is_some();
    let names: Vec<String> =
        j["emitter"].as_array().into_iter().flatten().filter_map(|e| e["name"].as_str().map(String::from)).collect();
    let old = match names.iter().position(|n| n == path[0]) {
        Some(i) => dig(&mut j["emitter"][i], &path[1..], new, key)?,
        None => dig(&mut j, path, new, key).with_context(|| format!("the emitters are {}", names.join(", ")))?,
    };
    if set {
        w.put_effect(name, serde_json::from_value(j).with_context(|| key.to_string())?)?;
    }
    Ok(old)
}
fn time_scale(s: &mut Session, new: Option<Value>) -> Result<Value> {
    let old = s.e.game.world.borrow().time_scale;
    if let Some(v) = new {
        s.e.game.eval(&format!("time.scale = {v}"))?;
    }
    Ok(json!(old))
}
fn entity(s: &mut Session, key: &str, name: &str, field: &str, new: Option<Value>) -> Result<Value> {
    let old = {
        let w = s.e.game.world.borrow();
        let e = w.find(name).and_then(|i| w.get(i)).with_context(|| {
            format!("'{key}': '{name}' is neither env, quality, material, time nor an entity of the scene")
        })?;
        match field {
            "pos" => json!(e.pos.to_array()),
            "yaw" => {
                json!(e.char.as_ref().map_or_else(|| e.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees(), |c| c.yaw))
            }
            "scale" => json!(e.scale.x),
            "tint" => json!(e.tint),
            "glow" => json!(e.glow),
            "snow" => json!(e.snow),
            "dirt" => json!(e.dirt),
            "visible" => json!(e.visible),
            "dissolve" => json!(e.dissolve),
            x => bail!("'{x}' cannot be set. Allowed: pos, yaw, scale, tint, glow, snow, dirt, visible, dissolve"),
        }
    };
    if let Some(mut v) = new {
        if field == "tint" {
            tint(&mut v, &old);
        }
        s.e.game.eval(&format!("world:find({name:?}).{field} = {}", lua(&v, true)))?;
    }
    Ok(old)
}

/// Wert für einen Shader des Spiels an einem einzelnen Ding
fn shade(s: &mut Session, key: &str, name: &str, field: &str, new: Option<Value>) -> Result<Value> {
    let old = {
        let w = s.e.game.world.borrow();
        let e = w.find(name).and_then(|i| w.get(i));
        let e = e.with_context(|| format!("'{key}': there is no entity '{name}' in this scene"))?;
        json!(e.shade.as_ref().and_then(|s| s.get(field)))
    };
    if let Some(v) = new {
        s.e.game.eval(&format!("world:find({name:?}):shade{{ {field} = {} }}", lua(&v, false)))?;
    }
    Ok(old)
}

/// Text zu JSON: Zahlen, Listen und Wahrheitswerte erkennen, sonst Text.
pub fn parse(v: &str) -> Value {
    if v.contains(';') {
        return Value::Array(v.trim_matches(['[', ']']).split(';').map(|x| parse(x.trim())).collect());
    }
    serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.into()))
}
fn lua(v: &Value, vectors: bool) -> String {
    match v {
        Value::Array(a) if vectors && a.len() == 3 => format!("v3({}, {}, {})", a[0], a[1], a[2]),
        Value::Array(a) => format!("{{ {} }}", a.iter().map(|x| lua(x, false)).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => {
            let all = o.iter().map(|(k, v)| format!("{k} = {}", lua(v, false)));
            format!("{{ {} }}", all.collect::<Vec<_>>().join(", "))
        }
        Value::Null => "nil".into(),
        v => v.to_string(),
    }
}
/// Wert unter einem Pfad wie `a.tint` holen und wahlweise ersetzen.
fn dig(root: &mut Value, path: &[&str], new: Option<Value>, full: &str) -> Result<Value> {
    let mut at = root;
    for p in path {
        let have = at.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
        at = at.get_mut(*p).with_context(|| format!("{full}: '{p}' does not exist. Available: {have}"))?;
    }
    let old = at.clone();
    if let Some(n) = new {
        *at = n;
    }
    Ok(old)
}
/// Drei Werte sind nur die Farbe, dann bleibt die alte Stärke.
fn tint(v: &mut Value, old: &Value) {
    if let (Value::Array(v), Value::Array(old)) = (v, old)
        && v.len() == 3
    {
        v.extend_from_slice(&old[3..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tint_keeps_its_strength() {
        let old = json!([1.0, 1.0, 1.0, 0.7]);
        for (text, want) in [("1;0;0", json!([1, 0, 0, 0.7])), ("1;0;0;0.2", json!([1, 0, 0, 0.2]))] {
            let mut v = parse(text);
            tint(&mut v, &old);
            assert_eq!(v, want);
        }
    }
}
