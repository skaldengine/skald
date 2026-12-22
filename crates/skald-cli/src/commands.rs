//! Befehle an das laufende Spiel. Eine Tabelle für Kommandozeile, Hilfe und MCP.
use crate::{
    dev::Dev,
    engine::{Engine, Eye, Img},
    session::Session,
};
use anyhow::{Context, Result, bail};
use glam::Vec3;
use serde_json::{Map, Value, json};
use skald_core::input::{ACTIONS, Input, Replay};
use std::{path::PathBuf, time::Duration};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Text,
    Num,
    Bool,
    Vec3,
    /// Mit Komma getrennt
    List,
}
use Kind::*;
#[derive(Clone, Copy)]
pub struct Arg {
    pub name: &'static str,
    pub kind: Kind,
    pub need: bool,
    pub help: &'static str,
}
const fn a(name: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { name, kind, need: false, help }
}
const fn n(name: &'static str, kind: Kind, help: &'static str) -> Arg {
    Arg { name, kind, need: true, help }
}
pub struct Command {
    pub name: &'static str,
    pub help: &'static str,
    /// Pflichtangaben zuerst: Sie dürfen auf der Kommandozeile ohne Namen stehen.
    pub args: &'static [Arg],
}
const V: [Arg; 7] = [
    a(
        "at",
        Text,
        "Frame this entity of the scene, for example boss. With :bone only the area around that bone, for example held:head",
    ),
    a(
        "side",
        Text,
        "Side to look at 'at' from: front, back, left, right, top, drei (oblique, default) or an angle in degrees",
    ),
    a("dist", Num, "Distance to 'at' as a multiple of its size, default 1"),
    a("cam", Vec3, "Camera position x,y,z"),
    a("target", Vec3, "Point to look at x,y,z"),
    a("fov", Num, "Field of view in degrees"),
    a(
        "debug",
        Num,
        "Debug view: 1 colour, 2 normals, 3 roughness/metal/snow as red/green/blue, 4 received light, 5 occlusion, 6 distance, 7 clusters",
    ),
];
macro_rules! view { ($($x:expr),* $(,)?) => { &[$($x,)* V[0], V[1], V[2], V[3], V[4], V[5], V[6]] } }

pub const COMMANDS: &[Command] = &[
    Command {
        name: "look",
        help: "Picture of this moment. The view also stays active for before/after comparisons; --reset returns to the game camera.",
        args: view![
            a("out", Text, "Output file, default cache/dev/look.png"),
            a("ui", Bool, "Draw the interface too, default yes with the game camera"),
            a("reset", Bool, "Back to the game camera"),
            a("frames", Num, "Frames for the picture to settle, default 32")
        ],
    },
    Command {
        name: "change",
        help: "Wait for the last file change and report it: comparison picture, changed area, errors with line, GPU cost before and after.",
        args: &[],
    },
    Command {
        name: "variants",
        help: "Try several values for one key and show them on one labelled sheet. The old value is restored afterwards.",
        args: view![
            n("key", Text, "As for set, for example env.fog or material.gold.a.rough"),
            n("values", List, "Values separated by commas. Colours use semicolons: 1;0.8;0.5,1;1;1"),
            a("cols", Num, "Columns"),
            a("out", Text, "Output file")
        ],
    },
    Command {
        name: "set",
        help: "Change a value in the running game without a file. Without value: show it. Keys: env.*, quality.*, material.<name>.*, <entity>.pos/yaw/scale/tint/glow/snow/visible/dissolve, time.scale",
        args: &[n("key", Text, "Key"), a("value", Text, "New value: 0.5, true, 1;0.8;0.5")],
    },
    Command {
        name: "query",
        help: "State of the world as JSON: entities with position, animation and speed; camera, counts, store.",
        args: &[a("filter", Text, "Name, model or tag")],
    },
    Command {
        name: "eval",
        help: "Run Luau in the game and return the result. Example: world:find('held'):play('hieb1')",
        args: &[n("code", Text, "Luau code")],
    },
    Command {
        name: "state",
        help: "Short overview: scene, time, frame rate, errors, warnings, last output of print().",
        args: &[],
    },
    Command {
        name: "perf",
        help: "Measure GPU time per pass, with memory, resolution and warnings.",
        args: view![
            a("frames", Num, "Frames to measure, default 90"),
            a("memory", Bool, "List the largest memory allocations")
        ],
    },
    Command {
        name: "press",
        help: "Press keys and run the game on by that many frames at once.",
        args: &[
            a(
                "keys",
                List,
                "Actions: attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, left, right, up, down, walk",
            ),
            a("move", Text, "Walking direction x;y, forward is 0;1"),
            a("turn", Text, "Camera turn per frame in degrees x;y"),
            a("frames", Num, "How long the keys are held, default 6"),
            a("after", Num, "Frames without input afterwards, default 0"),
        ],
    },
    Command {
        name: "step",
        help: "Pause the game and run it on by some frames (60 per second).",
        args: &[a("frames", Num, "Default 1"), a("seconds", Num, "Instead of frames")],
    },
    Command {
        name: "strip",
        help: "Movement as a sheet of pictures: photograph the given moments from now on, then return to the start.",
        args: view![
            n("times", List, "Seconds from now, for example 0.1,0.2,0.3"),
            a("code", Text, "Luau to run before the first frame"),
            a("cols", Num, "Columns, default 4"),
            a("keep", Bool, "Do not rewind"),
            a("out", Text, "Output file")
        ],
    },
    Command {
        name: "rewind",
        help: "Go back in time: rebuilds the game and replays the same inputs up to the earlier moment.",
        args: &[a("seconds", Num, "Default 3")],
    },
    Command {
        name: "restart",
        help: "Start the scene again with an empty store (--keep: keep the store).",
        args: &[a("scene", Text, "Another scene"), a("keep", Bool, "Keep the store")],
    },
    Command { name: "pause", help: "Pause the game.", args: &[] },
    Command { name: "resume", help: "Let the game run on.", args: &[] },
    Command {
        name: "bot",
        help: "Let a bot from bots/ play, 'off' stops it.",
        args: &[n("name", Text, "File name without extension, or off")],
    },
    Command {
        name: "replay",
        help: "Write inputs, eval commands and the store since the start to a file (save), or play a recording (load).",
        args: &[n("do", Text, "save or load"), n("file", Text, "File")],
    },
    Command { name: "quit", help: "End the dev mode.", args: &[] },
];

type Args = Map<String, Value>;
fn num(a: &Args, k: &str) -> Option<f32> {
    a.get(k).and_then(|v| v.as_f64()).map(|v| v as f32)
}
fn text<'a>(a: &'a Args, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str())
}
fn yes(a: &Args, k: &str) -> bool {
    a.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}
fn list(a: &Args, k: &str) -> Vec<String> {
    match a.get(k) {
        Some(Value::Array(v)) => v.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), String::from)).collect(),
        Some(Value::String(s)) => s.split(',').map(|s| s.trim().to_string()).collect(),
        Some(v) => vec![v.to_string()],
        None => vec![],
    }
}
fn floats<const N: usize>(a: &Args, k: &str) -> Result<Option<[f32; N]>> {
    let n: Vec<f32> = match a.get(k) {
        None => return Ok(None),
        Some(Value::Array(v)) => v.iter().filter_map(|v| v.as_f64()).map(|v| v as f32).collect(),
        Some(Value::String(s)) => s.split([',', ';']).filter_map(|s| s.trim().parse().ok()).collect(),
        _ => vec![],
    };
    n.try_into().map(Some).map_err(|_| anyhow::anyhow!("{k}: expected {N} numbers"))
}

/// Kamera aus den Angaben. `None`: nichts angegeben.
pub fn eye(e: &Engine, a: &Args) -> Result<Option<Eye>> {
    let mut o = Eye {
        pos: floats(a, "cam")?.map(Vec3::from),
        target: floats(a, "target")?.map(Vec3::from),
        fov: num(a, "fov"),
        debug: num(a, "debug").unwrap_or(0.0) as u32,
    };
    if let Some(at) = text(a, "at") {
        let w = e.game.world.borrow();
        let (name, bone) = at.split_once(':').map_or((at, None), |(n, b)| (n, Some(b)));
        let have =
            || w.entities.iter().map(|e| e.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
        let x = w
            .find(name)
            .and_then(|i| w.get(i))
            .or_else(|| w.entities.iter().find(|e| e.model == name))
            .with_context(|| format!("'{name}' does not exist. Available: {}", have()))?;
        let (mut c, mut r) = e.a.models.get(&x.model).map_or((Vec3::ZERO, 0.5), |m| (m.center, m.radius));
        c = x.xform().transform_point3(c);
        r *= x.scale.max_element();
        if let Some(b) = bone {
            c = x
                .char
                .as_ref()
                .and_then(|c| c.anim.bone_pos(b))
                .with_context(|| format!("'{name}' has no bone '{b}'"))?;
            r *= 0.22;
        }
        let yaw = x.char.as_ref().map_or_else(|| x.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees(), |c| c.yaw);
        let (turn, up) = match text(a, "side").unwrap_or("drei") {
            "front" => (0.0, 0.08),
            "back" => (180.0, 0.08),
            "left" => (90.0, 0.08),
            "right" => (-90.0, 0.08),
            "top" => (0.0, 12.0),
            "drei" => (-35.0, 0.22),
            s => (s.parse::<f32>().context("side: expected front, back, left, right, top, drei or degrees")?, 0.15),
        };
        let y = (yaw + turn).to_radians();
        let fov = o.fov.unwrap_or(32.0);
        let dir = Vec3::new(-y.sin(), up, -y.cos()).normalize();
        let d = r / (fov.to_radians() * 0.5).sin() * num(a, "dist").unwrap_or(1.0);
        let mut p = c + dir * d;
        p.y = p.y.max(w.ground(p.x, p.z) + 0.15);
        (o.pos, o.target, o.fov) = (o.pos.or(Some(p)), o.target.or(Some(c)), Some(fov));
    }
    Ok((o.free() || o.debug != 0).then_some(o))
}

/// Text zu JSON: Zahlen, Listen und Wahrheitswerte erkennen, sonst Text.
fn parse(v: &str) -> Value {
    if v.contains(';') {
        return Value::Array(v.trim_matches(['[', ']']).split(';').map(|x| parse(x.trim())).collect());
    }
    serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.into()))
}
fn lua(v: &Value, vectors: bool) -> String {
    match v {
        Value::Array(a) if vectors && a.len() == 3 => format!("v3({}, {}, {})", a[0], a[1], a[2]),
        Value::Array(a) => format!("{{ {} }}", a.iter().map(|x| lua(x, false)).collect::<Vec<_>>().join(", ")),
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
/// Wert lesen und wahlweise setzen. Rückgabe: alter Wert.
pub fn set(d: &mut Dev, s: &mut Session, key: &str, new: Option<Value>) -> Result<Value> {
    let p: Vec<&str> = key.split('.').collect();
    match p[0] {
        "env" if p.len() == 2 => {
            let mut j = serde_json::to_value(&s.e.game.world.borrow().scene.env)?;
            let old = dig(&mut j, &p[1..], None, key)?;
            if let Some(v) = new {
                s.e.game.eval(&format!("world.env.{} = {}", p[1], lua(&v, false)))?;
            }
            Ok(old)
        }
        "quality" if p.len() == 2 => {
            let mut j = serde_json::to_value(s.e.r.quality)?;
            let set = new.is_some();
            let old = dig(&mut j, &p[1..], new, key)?;
            if set {
                s.e.r.quality = serde_json::from_value(j).with_context(|| key.to_string())?;
                s.auto_scale &= p[1] != "scale";
            }
            Ok(old)
        }
        "material" if p.len() >= 3 => {
            let mut mats = d.mats.clone();
            let have = mats.iter().map(|m| m.0.clone()).collect::<Vec<_>>().join(", ");
            let m = mats
                .iter_mut()
                .find(|m| m.0 == p[1])
                .with_context(|| format!("Material '{}' does not exist. Available: {have}", p[1]))?;
            let mut j = serde_json::to_value(&m.1)?;
            let set = new.is_some();
            let old = dig(&mut j, &p[2..], new, key)?;
            if set {
                m.1 = serde_json::from_value(j).with_context(|| key.to_string())?;
                s.e.r.res.set_materials(&mats)?;
                s.e.r.res.commit()?;
                d.mats = mats;
            }
            Ok(old)
        }
        "time" if key == "time.scale" => {
            let old = s.e.game.world.borrow().time_scale;
            if let Some(v) = new {
                s.e.game.eval(&format!("time.scale = {v}"))?;
            }
            Ok(json!(old))
        }
        name if p.len() == 2 => {
            let old = {
                let w = s.e.game.world.borrow();
                let e = w.find(name).and_then(|i| w.get(i)).with_context(|| {
                    format!("'{key}': '{name}' is neither env, quality, material, time nor an entity of the scene")
                })?;
                match p[1] {
                    "pos" => json!(e.pos.to_array()),
                    "yaw" => json!(
                        e.char.as_ref().map_or_else(|| e.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees(), |c| c.yaw)
                    ),
                    "scale" => json!(e.scale.x),
                    "tint" => json!(e.tint),
                    "glow" => json!(e.glow),
                    "snow" => json!(e.snow),
                    "visible" => json!(e.visible),
                    "dissolve" => json!(e.dissolve),
                    x => bail!("'{x}' cannot be set. Allowed: pos, yaw, scale, tint, glow, snow, visible, dissolve"),
                }
            };
            if let Some(mut v) = new {
                if p[1] == "tint" {
                    tint(&mut v, &old);
                }
                s.e.game.eval(&format!("world:find({name:?}).{} = {}", p[1], lua(&v, true)))?;
            }
            Ok(old)
        }
        _ => bail!(
            "'{key}': expected env.<value>, quality.<value>, material.<name>.<value>, <entity>.<value> or time.scale"
        ),
    }
}

/// Mittlere Zeiten je Abschnitt über mehrere Bilder desselben Moments.
pub fn measure(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Vec<(String, f32)>> {
    let mut sum: Vec<(String, f32)> = vec![];
    // Steht das Spiel auf einem Schnitt, begänne sonst jedes Bild ohne Vorwissen
    let cut = std::mem::replace(&mut e.game.world.borrow_mut().cut, false);
    for i in 0..frames + 4 {
        e.draw(None, eye)?;
        if i < 4 {
            continue;
        }
        for (n, t) in e.timings() {
            match sum.iter_mut().find(|x| x.0 == n) {
                Some(x) => x.1 += t / frames as f32,
                None => sum.push((n, t / frames as f32)),
            }
        }
    }
    e.game.world.borrow_mut().cut = cut;
    Ok(sum)
}
pub fn warnings(s: &Session, gpu: f32) -> Vec<String> {
    let mut w = vec![];
    let b = s.budget();
    if gpu > b {
        w.push(format!("The GPU needs {gpu:.1} ms, the target is {b:.1} ms. 'skald perf' shows which pass costs most"));
    }
    let n = s.e.game.world.borrow().entities.iter().filter(|e| !e.model.is_empty() && e.visible).count();
    if n > skald_render::MAX_INST as usize {
        w.push(format!(
            "The scene has {n} visible entities, only {} are drawn. Lower 'count' in [[scatter]]",
            skald_render::MAX_INST
        ));
    }
    let (u, t) = s.e.gpu.memory();
    if u as f64 > t as f64 * 0.85 {
        w.push(format!(
            "Graphics memory is almost full: {} of {} MB. 'skald perf --memory' shows the largest allocations",
            u >> 20,
            t >> 20
        ));
    }
    let m = s.meter.avg(120);
    if m[1] > 8.0 {
        w.push(format!("Scripts and physics need {:.1} ms per frame", m[1]));
    }
    for x in s.e.gpu.messages.0.lock().iter().take(5) {
        w.push(format!("Vulkan: {x}"));
    }
    w
}
pub fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}
fn out(d: &Dev, a: &Args, name: &str) -> PathBuf {
    text(a, "out").map(PathBuf::from).unwrap_or_else(|| d.dir.join(name))
}

/// Führt einen Befehl aus. `images` in der Antwort nennt Bilddateien.
pub fn run(d: &mut Dev, s: &mut Session, name: &str, a: &Args) -> Result<Value> {
    let c = COMMANDS.iter().find(|c| c.name == name).with_context(|| {
        format!(
            "Unknown command '{name}'. Available: {}",
            COMMANDS.iter().map(|c| c.name).collect::<Vec<_>>().join(", ")
        )
    })?;
    for k in a.keys() {
        anyhow::ensure!(
            c.args.iter().any(|x| x.name == k),
            "{name}: unknown option '{k}'. Allowed: {}",
            c.args.iter().map(|x| x.name).collect::<Vec<_>>().join(", ")
        );
    }
    for x in c.args.iter().filter(|x| x.need) {
        anyhow::ensure!(a.contains_key(x.name), "{name}: '{}' is missing ({})", x.name, x.help);
    }
    let view = eye(&s.e, a)?;
    let dt = 1.0 / 60.0;
    match name {
        "look" => {
            if yes(a, "reset") {
                d.eye = Eye::default();
            }
            if let Some(v) = view {
                d.eye = v;
            }
            let ui = a.get("ui").and_then(|v| v.as_bool()).unwrap_or(!d.eye.free());
            let i = d.picture(s, num(a, "frames").unwrap_or(32.0) as u32, ui)?;
            let p = out(d, a, "look.png");
            i.save(&p)?;
            let w = s.e.game.world.borrow();
            let gpu: f32 = s.e.timings().iter().map(|x| x.1).sum();
            Ok(
                json!({"images": [p], "time": w.time, "scene": w.scene_name, "camera": {"pos": d.eye.pos.unwrap_or(w.cam.pos).to_array(), "target": d.eye.target.unwrap_or(w.cam.target).to_array(), "fov": d.eye.fov.unwrap_or(w.cam.fov)}, "gpu_ms": r2(gpu), "error": s.error}),
            )
        }
        "change" => {
            d.settle_files(s, Duration::from_millis(400))?;
            Ok(d.last.clone().unwrap_or(json!({"id": 0, "note": "No file has changed since the start"})))
        }
        "set" => {
            let key = text(a, "key").context("key: expected text")?;
            let v = a.get("value").map(|v| v.as_str().map_or_else(|| v.clone(), parse));
            let old = set(d, s, key, v.clone())?;
            Ok(match v {
                Some(v) => {
                    json!({"key": key, "old": old, "new": v, "note": "Lasts only until the file is loaded again. Write it into the file to keep it."})
                }
                None => json!({"key": key, "value": old}),
            })
        }
        "variants" => {
            let key = text(a, "key").context("key: expected text")?;
            let e = view.unwrap_or(d.eye);
            let old = set(d, s, key, None)?;
            let evals = s.e.game.replay.evals.clone();
            let mut pics = vec![];
            let mut fail = None;
            for v in list(a, "values") {
                if let Err(e) = set(d, s, key, Some(parse(&v))) {
                    fail = Some(e);
                    break;
                }
                let keep = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
                s.e.label(&format!("{key} = {v}"));
                let i = s.e.settle(&e, 28, true);
                s.e.game.world.borrow_mut().ui.items = keep;
                pics.push(i?);
            }
            set(d, s, key, Some(old.clone()))?;
            s.e.game.replay.evals = evals;
            if let Some(e) = fail {
                return Err(e);
            }
            anyhow::ensure!(!pics.is_empty(), "variants: 'values' is empty");
            let cols = num(a, "cols").map_or(if pics.len() <= 4 { 2 } else { 3 }, |c| c as u32);
            let p = out(d, a, "variants.png");
            Img::sheet(&pics.iter().map(|i| i.half(2)).collect::<Vec<_>>(), cols).save(&p)?;
            Ok(json!({"images": [p], "key": key, "restored": old}))
        }
        "query" => Ok(s.e.game.world.borrow().query(text(a, "filter").unwrap_or(""))),
        "eval" => Ok(json!({"result": s.e.game.eval(text(a, "code").context("code: expected text")?)?})),
        "state" => {
            let m = s.meter.avg(120);
            let w = s.e.game.world.borrow();
            let n = w.log.len().saturating_sub(12);
            Ok(
                json!({"game": s.e.a.info.title, "scene": w.scene_name, "time": w.time, "frames": s.e.game.replay.frames.len(), "paused": s.paused, "bot": s.e.game.bot, "error": s.error, "file_error": s.banner,
                "fps": if m[0] > 0.0 { r2(1000.0 / m[0]) } else { 0.0 }, "gpu_ms": r2(m[2]), "cpu_ms": r2(m[1]), "worst_ms": r2(s.meter.worst()), "resolution": s.e.r.render_size(), "output": s.e.size, "warnings": warnings(s, m[2]), "log": w.log[n..], "last_change": d.last.as_ref().map(|l| l["id"].clone())}),
            )
        }
        "perf" => {
            let e = view.unwrap_or(d.eye);
            let f = (num(a, "frames").unwrap_or(90.0) as u32).max(8);
            let mut t = measure(&mut s.e, &e, f)?;
            let sum: f32 = t.iter().map(|x| x.1).sum();
            t.sort_by(|a, b| b.1.total_cmp(&a.1));
            let (u, total) = s.e.gpu.memory();
            let mut j = json!({"gpu_ms": r2(sum), "budget_ms": r2(s.budget()), "fps_possible": (1000.0 / sum.max(0.1)).round(), "passes": t.iter().map(|x| json!([x.0, r2(x.1)])).collect::<Vec<_>>(), "render": s.e.r.render_size(), "output": s.e.size, "scale": s.e.r.quality.scale,
                "clusters": s.e.r.stats_clusters, "triangles": s.e.r.stats_tris, "vram_mb": [u >> 20, total >> 20], "warnings": warnings(s, sum)});
            if yes(a, "memory") {
                j["memory"] =
                    s.e.gpu.memory_by_name().iter().take(30).map(|(n, c, b)| json!([n, c, b >> 20])).collect();
            }
            Ok(j)
        }
        "press" => {
            let mut i = Input {
                dt,
                mv: floats(a, "move")?.unwrap_or_default().into(),
                look: floats(a, "turn")?.unwrap_or_default().into(),
                ..Default::default()
            };
            for k in list(a, "keys").iter().filter(|k| !k.is_empty()) {
                i.down |= Input::action(k)
                    .with_context(|| format!("Unknown action '{k}'. Allowed: {}", ACTIONS.join(", ")))?;
            }
            s.advance(i, num(a, "frames").unwrap_or(6.0) as u32, &d.eye)?;
            s.advance(Input { dt, ..Default::default() }, num(a, "after").unwrap_or(0.0) as u32, &d.eye)?;
            moment(s)
        }
        "step" => {
            s.paused = true;
            let f = num(a, "seconds").map(|x| x * 60.0).or(num(a, "frames")).unwrap_or(1.0);
            s.advance(Input { dt, ..Default::default() }, f.round() as u32, &d.eye)?;
            moment(s)
        }
        "strip" => {
            let start = s.e.game.replay.frames.len();
            let e = view.unwrap_or(d.eye);
            let evals = s.e.game.replay.evals.clone();
            let times: Vec<f32> = list(a, "times")
                .iter()
                .map(|t| t.parse().with_context(|| format!("times: '{t}' is not a number")))
                .collect::<Result<_>>()?;
            anyhow::ensure!(!times.is_empty(), "strip: 'times' is empty");
            if let Some(c) = text(a, "code") {
                s.e.game.eval(c)?;
            }
            let (mut now, mut pics) = (0u32, vec![]);
            for t in &times {
                let goal = ((t * 60.0).round() as u32).max(1);
                s.advance(Input { dt, ..Default::default() }, goal.saturating_sub(now), &e)?;
                now = now.max(goal);
                s.e.label(&format!("{t:.2} s"));
                s.e.draw(None, &e)?;
                pics.push(s.e.capture()?.half(2));
            }
            if !yes(a, "keep") {
                s.e.game.replay.evals = evals;
                let g = s.e.game.resimulate(&s.e.a, start, Duration::from_secs(60))?;
                s.e.replace(g)?;
            }
            let p = out(d, a, "strip.png");
            Img::sheet(&pics, num(a, "cols").unwrap_or(4.0) as u32).save(&p)?;
            Ok(json!({"images": [p], "times": times}))
        }
        "rewind" => {
            let f = &s.e.game.replay.frames;
            let (mut left, mut at) = (num(a, "seconds").unwrap_or(3.0), f.len());
            while at > 0 && left > 0.0 {
                at -= 1;
                left -= f[at].dt;
            }
            let g = s.e.game.resimulate(&s.e.a, at, Duration::from_secs(60))?;
            s.e.replace(g)?;
            s.error = None;
            moment(s)
        }
        "restart" => {
            let sc = text(a, "scene").map(String::from).unwrap_or_else(|| s.e.game.world.borrow().scene_name.clone());
            let st = if yes(a, "keep") { s.e.game.world.borrow().store.clone() } else { Default::default() };
            let g = skald_core::script::Game::new(&s.e.a, &sc, st)?;
            s.e.replace(g)?;
            s.error = None;
            moment(s)
        }
        "pause" | "resume" => {
            s.paused = name == "pause";
            moment(s)
        }
        "bot" => {
            let n = text(a, "name").context("name: expected text")?;
            s.e.game.set_bot(&s.e.a, (n != "off").then_some(n))?;
            moment(s)
        }
        "replay" => {
            let p = PathBuf::from(text(a, "file").context("file: expected text")?);
            match text(a, "do").unwrap_or("") {
                "save" => s.e.game.replay.save(&p)?,
                "load" => {
                    let r = Replay::load(&p)?;
                    let g = skald_core::script::Game::play(&s.e.a, &r, usize::MAX)?;
                    s.e.replace(g)?;
                }
                x => bail!("replay: unknown '{x}'. Allowed: save, load"),
            }
            moment(s)
        }
        "quit" => {
            d.quit = true;
            Ok(json!({"note": "Dev mode ended"}))
        }
        _ => unreachable!(),
    }
}
fn moment(s: &Session) -> Result<Value> {
    if let Some(e) = &s.error {
        bail!("{e}");
    }
    let w = s.e.game.world.borrow();
    Ok(json!({"scene": w.scene_name, "time": w.time, "frames": s.e.game.replay.frames.len(), "paused": s.paused}))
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
