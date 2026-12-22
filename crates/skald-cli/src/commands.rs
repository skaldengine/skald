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
    a("at", Text, "Ding aus der Szene formatfüllend zeigen, z. B. boss. Mit :Knochen nur dessen Umgebung, z. B. held:head"),
    a("side", Text, "Blickseite zu 'at': front, back, left, right, top, drei (schräg, Vorgabe) oder Winkel in Grad"),
    a("dist", Num, "Abstand zu 'at' als Vielfaches der Größe, Vorgabe 1"),
    a("cam", Vec3, "Kameraposition x,y,z"),
    a("target", Vec3, "Blickziel x,y,z"),
    a("fov", Num, "Öffnungswinkel in Grad"),
    a("debug", Num, "Kontrollansicht: 1 Farbe, 2 Normalen, 3 Rauheit/Metall/Schnee als Rot/Grün/Blau, 4 Licht ohne Farbe, 5 Verdeckung, 6 Entfernung, 7 Cluster"),
];
macro_rules! view { ($($x:expr),* $(,)?) => { &[$($x,)* V[0], V[1], V[2], V[3], V[4], V[5], V[6]] } }

pub const COMMANDS: &[Command] = &[
    Command { name: "look", help: "Bild vom jetzigen Moment. Die Ansicht gilt danach auch für Vorher-Nachher-Vergleiche; --reset nimmt wieder die Spielkamera.", args: view![a("out", Text, "Zieldatei, Vorgabe cache/dev/look.png"), a("ui", Bool, "Oberfläche mitzeichnen, Vorgabe ja bei Spielkamera"), a("reset", Bool, "Zurück zur Spielkamera"), a("frames", Num, "Bilder zum Einschwingen, Vorgabe 32")] },
    Command { name: "change", help: "Letzte Dateiänderung abwarten und auswerten: Vergleichsbild, geänderte Fläche, Fehler mit Zeile, Leistung vorher/nachher.", args: &[] },
    Command { name: "variants", help: "Einen Wert mehrfach ausprobieren und als beschrifteten Bilderbogen zeigen. Danach gilt wieder der alte Wert.", args: view![n("key", Text, "Wie bei set, z. B. env.fog oder material.gold.a.rough"), n("values", List, "Werte, mit Komma getrennt. Farben mit Strichpunkt: 1;0.8;0.5,1;1;1"), a("cols", Num, "Spalten"), a("out", Text, "Zieldatei")] },
    Command { name: "set", help: "Wert im laufenden Spiel ändern, ohne Datei. Ohne value: anzeigen. Schlüssel: env.*, quality.*, material.<name>.*, <ding>.pos/yaw/scale/tint/glow/snow/visible/dissolve, time.scale", args: &[n("key", Text, "Schlüssel"), a("value", Text, "Neuer Wert: 0.5, true, 1;0.8;0.5")] },
    Command { name: "query", help: "Zustand der Welt als JSON: Dinge mit Ort, Animation, Tempo; Kamera, Zähler, Spielstand.", args: &[a("filter", Text, "Name, Modell oder Tag")] },
    Command { name: "eval", help: "Luau im laufenden Spiel ausführen, gibt das Ergebnis zurück. Beispiel: world:find('held'):play('hieb1')", args: &[n("code", Text, "Luau-Text")] },
    Command { name: "state", help: "Kurzüberblick: Szene, Zeit, Bildrate, Fehler, Warnungen, letzte Ausgaben von print().", args: &[] },
    Command { name: "perf", help: "Zeit auf der Grafikkarte je Abschnitt messen, dazu Speicher, Auflösung und Warnungen.", args: view![a("frames", Num, "Messdauer in Bildern, Vorgabe 90"), a("memory", Bool, "Größte Speicherbelegungen auflisten")] },
    Command { name: "press", help: "Tasten drücken und das Spiel sofort so viele Bilder weiterrechnen.", args: &[a("keys", List, "Aktionen: attack, heavy, dodge, jump, lock, use, heal, sprint, pause, skip, block, left, right, up, down, walk"), a("move", Text, "Laufrichtung x;y, vorne = 0;1"), a("turn", Text, "Kameradrehung je Bild in Grad x;y"), a("frames", Num, "Wie lange gedrückt, Vorgabe 6"), a("after", Num, "Bilder danach ohne Eingabe, Vorgabe 0")] },
    Command { name: "step", help: "Spiel anhalten und um Bilder (60 je Sekunde) weiterrechnen.", args: &[a("frames", Num, "Vorgabe 1"), a("seconds", Num, "Statt frames")] },
    Command { name: "strip", help: "Bewegung als Bilderbogen: ab jetzt zu den genannten Zeitpunkten aufnehmen. Danach zurück zum Anfang.", args: view![n("times", List, "Sekunden ab jetzt, z. B. 0.1,0.2,0.3"), a("code", Text, "Luau vor dem ersten Bild"), a("cols", Num, "Spalten, Vorgabe 4"), a("keep", Bool, "Nicht zurückspulen"), a("out", Text, "Zieldatei")] },
    Command { name: "rewind", help: "Zurückspulen: baut das Spiel neu auf und spielt dieselben Eingaben bis zum früheren Moment.", args: &[a("seconds", Num, "Vorgabe 3")] },
    Command { name: "restart", help: "Szene von vorn, mit leerem Spielstand (--keep: Spielstand behalten).", args: &[a("scene", Text, "Andere Szene"), a("keep", Bool, "Spielstand behalten")] },
    Command { name: "pause", help: "Spiel anhalten.", args: &[] },
    Command { name: "resume", help: "Spiel weiterlaufen lassen.", args: &[] },
    Command { name: "bot", help: "Testspieler aus bots/ übernehmen lassen, 'off' beendet ihn.", args: &[n("name", Text, "Dateiname ohne Endung oder off")] },
    Command { name: "replay", help: "Eingaben, eval-Befehle und Spielstand seit dem Start speichern (save) oder eine Aufzeichnung abspielen (load).", args: &[n("do", Text, "save oder load"), n("file", Text, "Datei")] },
    Command { name: "quit", help: "Dev-Modus beenden.", args: &[] },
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
    n.try_into().map(Some).map_err(|_| anyhow::anyhow!("{k}: erwartet {N} Zahlen"))
}

/// Kamera aus den Angaben. `None`: nichts angegeben.
pub fn eye(e: &Engine, a: &Args) -> Result<Option<Eye>> {
    let mut o = Eye { pos: floats(a, "cam")?.map(Vec3::from), target: floats(a, "target")?.map(Vec3::from), fov: num(a, "fov"), debug: num(a, "debug").unwrap_or(0.0) as u32 };
    if let Some(at) = text(a, "at") {
        let w = e.game.world.borrow();
        let (name, bone) = at.split_once(':').map_or((at, None), |(n, b)| (n, Some(b)));
        let have = || w.entities.iter().map(|e| e.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
        let x = w.find(name).and_then(|i| w.get(i)).or_else(|| w.entities.iter().find(|e| e.model == name)).with_context(|| format!("'{name}' gibt es nicht. Vorhanden: {}", have()))?;
        let (mut c, mut r) = e.a.models.get(&x.model).map_or((Vec3::ZERO, 0.5), |m| (m.center, m.radius));
        c = x.xform().transform_point3(c);
        r *= x.scale.max_element();
        if let Some(b) = bone {
            c = x.char.as_ref().and_then(|c| c.anim.bone_pos(b)).with_context(|| format!("Knochen '{b}' gibt es bei '{name}' nicht"))?;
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
            s => (s.parse::<f32>().context("side: front, back, left, right, top, drei oder Grad")?, 0.15),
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
        at = at.get_mut(*p).with_context(|| format!("{full}: '{p}' gibt es nicht. Vorhanden: {have}"))?;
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
            let m = mats.iter_mut().find(|m| m.0 == p[1]).with_context(|| format!("Material '{}' gibt es nicht. Vorhanden: {have}", p[1]))?;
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
                let e = w.find(name).and_then(|i| w.get(i)).with_context(|| format!("'{key}': '{name}' ist weder env, quality, material, time noch ein Ding der Szene"))?;
                match p[1] {
                    "pos" => json!(e.pos.to_array()),
                    "yaw" => json!(e.char.as_ref().map_or_else(|| e.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees(), |c| c.yaw)),
                    "scale" => json!(e.scale.x),
                    "tint" => json!(e.tint),
                    "glow" => json!(e.glow),
                    "snow" => json!(e.snow),
                    "visible" => json!(e.visible),
                    "dissolve" => json!(e.dissolve),
                    x => bail!("'{x}' ist nicht einstellbar. Erlaubt: pos, yaw, scale, tint, glow, snow, visible, dissolve"),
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
        _ => bail!("'{key}': erwartet env.<wert>, quality.<wert>, material.<name>.<wert>, <ding>.<wert> oder time.scale"),
    }
}

/// Mittlere Zeiten je Abschnitt über mehrere Bilder desselben Moments.
pub fn measure(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Vec<(String, f32)>> {
    let mut sum: Vec<(String, f32)> = vec![];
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
    Ok(sum)
}
pub fn warnings(s: &Session, gpu: f32) -> Vec<String> {
    let mut w = vec![];
    let b = s.budget();
    if gpu > b {
        w.push(format!("Grafikkarte braucht {gpu:.1} ms, Ziel sind {b:.1} ms. 'skald perf' zeigt, welcher Abschnitt"));
    }
    let (u, t) = s.e.gpu.memory();
    if u as f64 > t as f64 * 0.85 {
        w.push(format!("Grafikspeicher fast voll: {} von {} MB. 'skald perf --memory' zeigt die größten", u >> 20, t >> 20));
    }
    let m = s.meter.avg(120);
    if m[1] > 8.0 {
        w.push(format!("Skript und Physik brauchen {:.1} ms je Bild", m[1]));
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
    let c = COMMANDS.iter().find(|c| c.name == name).with_context(|| format!("Befehl '{name}' gibt es nicht. Vorhanden: {}", COMMANDS.iter().map(|c| c.name).collect::<Vec<_>>().join(", ")))?;
    for k in a.keys() {
        anyhow::ensure!(c.args.iter().any(|x| x.name == k), "{name}: '{k}' gibt es nicht. Erlaubt: {}", c.args.iter().map(|x| x.name).collect::<Vec<_>>().join(", "));
    }
    for x in c.args.iter().filter(|x| x.need) {
        anyhow::ensure!(a.contains_key(x.name), "{name}: '{}' fehlt ({})", x.name, x.help);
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
            Ok(json!({"images": [p], "time": w.time, "scene": w.scene_name, "camera": {"pos": d.eye.pos.unwrap_or(w.cam.pos).to_array(), "target": d.eye.target.unwrap_or(w.cam.target).to_array(), "fov": d.eye.fov.unwrap_or(w.cam.fov)}, "gpu_ms": r2(gpu), "error": s.error}))
        }
        "change" => {
            d.settle_files(s, Duration::from_millis(400))?;
            Ok(d.last.clone().unwrap_or(json!({"id": 0, "note": "Seit dem Start wurde keine Datei geändert"})))
        }
        "set" => {
            let key = text(a, "key").context("key: Text erwartet")?;
            let v = a.get("value").map(|v| v.as_str().map_or_else(|| v.clone(), parse));
            let old = set(d, s, key, v.clone())?;
            Ok(match v {
                Some(v) => json!({"key": key, "old": old, "new": v, "note": "Gilt nur bis zum Neuladen der Datei. Zum Behalten hineinschreiben."}),
                None => json!({"key": key, "value": old}),
            })
        }
        "variants" => {
            let key = text(a, "key").context("key: Text erwartet")?;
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
            anyhow::ensure!(!pics.is_empty(), "variants: 'values' ist leer");
            let cols = num(a, "cols").map_or(if pics.len() <= 4 { 2 } else { 3 }, |c| c as u32);
            let p = out(d, a, "varianten.png");
            Img::sheet(&pics.iter().map(|i| i.half(2)).collect::<Vec<_>>(), cols).save(&p)?;
            Ok(json!({"images": [p], "key": key, "restored": old}))
        }
        "query" => Ok(s.e.game.world.borrow().query(text(a, "filter").unwrap_or(""))),
        "eval" => Ok(json!({"result": s.e.game.eval(text(a, "code").context("code: Text erwartet")?)?})),
        "state" => {
            let m = s.meter.avg(120);
            let w = s.e.game.world.borrow();
            let n = w.log.len().saturating_sub(12);
            Ok(json!({"game": s.e.a.info.title, "scene": w.scene_name, "time": w.time, "frames": s.e.game.replay.frames.len(), "paused": s.paused, "bot": s.e.game.bot, "error": s.error, "file_error": s.banner,
                "fps": if m[0] > 0.0 { r2(1000.0 / m[0]) } else { 0.0 }, "gpu_ms": r2(m[2]), "cpu_ms": r2(m[1]), "worst_ms": r2(s.meter.worst()), "resolution": s.e.r.render_size(), "output": s.e.size, "warnings": warnings(s, m[2]), "log": w.log[n..], "last_change": d.last.as_ref().map(|l| l["id"].clone())}))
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
                j["memory"] = s.e.gpu.memory_by_name().iter().take(30).map(|(n, c, b)| json!([n, c, b >> 20])).collect();
            }
            Ok(j)
        }
        "press" => {
            let mut i = Input { dt, mv: floats(a, "move")?.unwrap_or_default().into(), look: floats(a, "turn")?.unwrap_or_default().into(), ..Default::default() };
            for k in list(a, "keys").iter().filter(|k| !k.is_empty()) {
                i.down |= Input::action(k).with_context(|| format!("Aktion '{k}' gibt es nicht. Erlaubt: {}", ACTIONS.join(", ")))?;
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
            let times: Vec<f32> = list(a, "times").iter().map(|t| t.parse().with_context(|| format!("times: '{t}' ist keine Zahl"))).collect::<Result<_>>()?;
            anyhow::ensure!(!times.is_empty(), "strip: 'times' ist leer");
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
                s.e.replace(g);
            }
            let p = out(d, a, "streifen.png");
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
            s.e.replace(g);
            s.error = None;
            moment(s)
        }
        "restart" => {
            let sc = text(a, "scene").map(String::from).unwrap_or_else(|| s.e.game.world.borrow().scene_name.clone());
            let st = if yes(a, "keep") { s.e.game.world.borrow().store.clone() } else { Default::default() };
            let g = skald_core::script::Game::new(&s.e.a, &sc, st)?;
            s.e.replace(g);
            s.error = None;
            moment(s)
        }
        "pause" | "resume" => {
            s.paused = name == "pause";
            moment(s)
        }
        "bot" => {
            let n = text(a, "name").context("name: Text erwartet")?;
            s.e.game.set_bot(&s.e.a, (n != "off").then_some(n))?;
            moment(s)
        }
        "replay" => {
            let p = PathBuf::from(text(a, "file").context("file: Text erwartet")?);
            match text(a, "do").unwrap_or("") {
                "save" => s.e.game.replay.save(&p)?,
                "load" => {
                    let r = Replay::load(&p)?;
                    let g = skald_core::script::Game::play(&s.e.a, &r, usize::MAX)?;
                    s.e.replace(g);
                }
                x => bail!("replay: '{x}'? Erlaubt: save, load"),
            }
            moment(s)
        }
        "quit" => {
            d.quit = true;
            Ok(json!({"note": "Dev-Modus beendet"}))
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
