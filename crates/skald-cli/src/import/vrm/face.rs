//! Aus den Ausdrücken einer VRM-Datei `faces/<name>.toml` machen: Lidschlag, Lippen, Blick und Stimmungen.
use super::moods::{self, Mood, Shape};
use crate::{
    import::{looks::free, material::num},
    names::slug,
};
use glam::Vec3;
use serde_json::Value;
use skald_asset::{RawMesh, RawMorph};
use skald_core::face::{Controls, FaceDesc};
use skald_read::gltf::Doc;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

pub struct Face {
    pub text: String,
    pub notes: Vec<String>,
}
/// Formen, die Figuren aus VRoid Studio neben ihren Ausdrücken haben. Damit können sie auch, was Skald eingebaut hat
const VROID: [(&str, &str, f32); 8] = [
    ("browDown", "Fcl_BRW_Angry", 1.0),
    ("browInnerUp", "Fcl_BRW_Sorrow", 1.0),
    ("browOuterUp", "Fcl_BRW_Surprised", 1.0),
    ("eyeWide", "Fcl_EYE_Spread", 0.8),
    ("eyeSquint", "Fcl_EYE_Fun", 0.6),
    ("mouthSmile", "Fcl_MTH_Fun", 1.0),
    ("mouthFrown", "Fcl_MTH_Angry", 0.8),
    ("mouthClose", "Fcl_MTH_Close", 1.0),
];
/// Laute von VRM und der Regler, der ihnen am nächsten kommt
const SOUNDS: [(&str, &str); 5] =
    [("aa", "jawOpen"), ("ih", "mouthStretch"), ("ou", "mouthPucker"), ("oh", "mouthFunnel"), ("ee", "mouthLowerDown")];
/// Blicke von VRM und was dabei jedes Auge tut
const LOOKS: [(&str, &[&str]); 4] = [
    ("lookUp", &["eyeLookUp"]),
    ("lookDown", &["eyeLookDown"]),
    ("lookLeft", &["eyeLookOutLeft", "eyeLookInRight"]),
    ("lookRight", &["eyeLookInLeft", "eyeLookOutRight"]),
];
/// Eingebaute Ausdrücke, aus denen der Datei gemischt. Nur für Gesichter, die nichts Feineres haben
const MIXED: [(&str, &[(&str, f32)]); 6] = [
    ("warm", &[("relaxed", 0.6)]),
    ("afraid", &[("surprised", 0.5), ("sad", 0.5)]),
    ("stern", &[("angry", 0.4)]),
    ("disgusted", &[("angry", 0.6), ("sad", 0.2)]),
    ("pain", &[("sad", 0.6), ("angry", 0.4)]),
    ("mournful", &[("sad", 1.0)]),
];

/// Alle Formziele, die etwas bewegen
type Moves<'a> = BTreeMap<&'a str, &'a RawMorph>;

/// `bone`: Name des Knochens zu einem Knoten der Datei
pub fn face(d: &Doc, mesh: &RawMesh, bone: impl Fn(usize) -> Option<String>) -> Option<Face> {
    let moves: Moves =
        mesh.morphs.targets.iter().filter(|t| !t.slots.is_empty()).map(|t| (t.name.as_str(), t)).collect();
    if !super::is(d) || moves.is_empty() {
        return None;
    }
    let mut all = moods::read(d);
    let mut notes = vec![];
    if all.iter().any(|m| m.paints) {
        notes.push("Expressions also change colours or pictures in the file. Only their shapes come along".into());
    }
    all.iter_mut().for_each(|m| m.shape.retain(|n, _| moves.contains_key(n.as_str())));
    all.retain(|m| !m.shape.is_empty());
    let mut l = Links { own: moves.keys().map(|n| plain(n)).collect(), shapes: BTreeMap::new() };
    // Gesichter für die Aufnahme mit dem Telefon haben die 52 Formen von ARKit als eigene Ausdrücke
    let arkit = Controls::new(std::iter::empty::<&str>());
    all.retain(|m| {
        let Some(n) = arkit.names().iter().find(|n| n.eq_ignore_ascii_case(&m.name)) else { return true };
        l.put(n, &m.shape, 1.0);
        false
    });
    let fine = l.has("mouthSmile");
    let take = |n: &str| all.iter().find(|m| m.name == n).map(|m| &m.shape);
    let lips = !l.has("jawOpen") && take("aa").is_some();
    match (take("blinkLeft"), take("blinkRight"), take("blink")) {
        (Some(a), Some(b), _) => {
            l.put("eyeBlinkLeft", a, 1.0);
            l.put("eyeBlinkRight", b, 1.0);
        }
        (_, _, Some(both)) => l.put("eyeBlink", both, 1.0),
        _ => {}
    }
    for (sound, to) in SOUNDS {
        take(sound).into_iter().for_each(|s| l.put(to, s, 1.0));
    }
    let by_shape = by_shape(d);
    for (look, to) in LOOKS.iter().filter(|_| by_shape) {
        let share = 1.0 / to.len() as f32;
        take(look).into_iter().for_each(|s| to.iter().for_each(|t| l.put(t, s, share)));
    }
    for (to, end, w) in VROID {
        if let Some(n) = moves.keys().find(|n| n.ends_with(end)) {
            l.put(to, &[(n.to_string(), w)].into(), 1.0);
        }
    }
    let mut text = eyes(d, by_shape, bone);
    if lips {
        // Diese Laute sind fertige Münder, keine Teile davon
        text += "\n[speech]\njaw = { jawOpen = 0.95 }\nwide = { mouthStretch = 0.85 }\n\
                 round = { mouthPucker = 0.8, mouthFunnel = 0.2 }\nshow = { mouthLowerDown = 0.25 }\n";
    }
    if !l.shapes.is_empty() {
        text += "\n# What the names of the engine move in this model\n[shapes]\n";
        l.shapes.iter().for_each(|(n, s)| writeln!(text, "{n} = {}", table(s)).unwrap());
    }
    let (shut, open) = (take("blink").or(take("blinkLeft")), take("aa"));
    let used = |n: &str| n.starts_with("blink") || LOOKS.iter().any(|l| l.0 == n) || SOUNDS.iter().any(|s| s.0 == n);
    let mine: Vec<&Mood> = all.iter().filter(|m| !used(&m.name)).collect();
    let usual = FaceDesc::parse("").ok()?.expressions;
    let mut taken = BTreeSet::new();
    let mut names = vec![];
    let mut put = |name: &str, s: &Shape, (closed, full): (bool, bool)| {
        let own = Some(slug(name)).filter(|n| !n.is_empty()).unwrap_or_else(|| name.into());
        let n = free(own, &mut taken);
        write!(text, "\n[expressions.{}]\nshape = {}\n", key(&n), table(s)).unwrap();
        // Haltung des Kopfes und Farbe wie beim eingebauten
        if let Some(u) = usual.get(if n == "relaxed" { "warm" } else { n.as_str() }) {
            let mut line = |k: &str, v: &[f32]| {
                if v.iter().any(|x| *x != 0.0) {
                    let v: Vec<String> = v.iter().map(|x| num(*x)).collect();
                    let v = if v.len() == 1 { v[0].clone() } else { format!("[{}]", v.join(", ")) };
                    writeln!(text, "{k} = {v}").unwrap();
                }
            };
            line("head", &u.head);
            line("gaze", &u.gaze);
            line("flush", &[u.flush]);
            u.blink.filter(|_| !closed).iter().for_each(|b| line("blink", &[*b]));
        }
        if closed {
            text.push_str("blink = 100              # the eyes are closed already\n");
        }
        if full {
            text.push_str("talk = 0.3               # leaves the mouth to the lips\n");
        }
        names.push(n);
    };
    for m in &mine {
        let over = |part: Option<&Shape>, most: f32| part.is_some_and(|p| share(&moves, &m.shape, p) > most);
        put(&m.name, &m.shape, (m.shut || over(shut, 0.5), m.mouth || over(open, 0.3)));
    }
    if !fine && !l.has("browDown") {
        for (n, parts) in MIXED.iter().filter(|x| mine.iter().all(|m| slug(&m.name) != x.0)) {
            let mix: Option<Vec<(&Shape, f32)>> = parts.iter().map(|(p, w)| Some((take(p)?, *w))).collect();
            let Some(mix) = mix else { continue };
            let mut s = Shape::new();
            mix.iter().flat_map(|(p, w)| p.iter().map(move |(n, v)| (n, v * w))).for_each(|(n, v)| {
                *s.entry(n.clone()).or_default() += v;
            });
            put(n, &s, (false, false));
        }
    }
    if !names.is_empty() {
        notes.push(format!("Its expressions for `e:express(\"{}\")`: {}", names[0], names.join(", ")));
    }
    Some(Face { text: text.trim_start().into(), notes })
}

/// Welche Regler was bewegen
struct Links {
    /// Formziele des Modells mit ausgeschriebener Seite
    own: BTreeSet<String>,
    shapes: BTreeMap<String, Shape>,
}
impl Links {
    /// Bewegt dieser Regler schon etwas? Ohne Seite genügt eine
    fn has(&self, n: &str) -> bool {
        let there = |n: &str| self.own.contains(n) || self.shapes.contains_key(n);
        let whole = n.strip_suffix("Left").or(n.strip_suffix("Right"));
        there(n) || there(&format!("{n}Left")) || whole.is_some_and(there)
    }
    fn put(&mut self, n: &str, s: &Shape, w: f32) {
        if !self.has(n) {
            self.shapes.insert(n.into(), s.iter().map(|(k, v)| (k.clone(), v * w)).collect());
        }
    }
}
/// `browDown_L` und `browDownLeft` meinen dasselbe, wie in `skald_core::face`
fn plain(n: &str) -> String {
    match (n.strip_suffix("_L"), n.strip_suffix("_R")) {
        (Some(n), _) => format!("{n}Left"),
        (_, Some(n)) => format!("{n}Right"),
        _ => n.into(),
    }
}
/// Wie viel von der Bewegung `b` steckt schon in `a`? 1 = alles
fn share(moves: &Moves, a: &Shape, b: &Shape) -> f32 {
    let way = |s: &Shape| {
        let mut m: BTreeMap<u32, Vec3> = BTreeMap::new();
        for (t, w) in s.iter().filter_map(|(n, w)| Some((moves.get(n.as_str())?, *w))) {
            t.slots.iter().zip(&t.pos).for_each(|(k, p)| *m.entry(*k).or_default() += Vec3::from(*p) * w);
        }
        m
    };
    let (a, b) = (way(a), way(b));
    let all: f32 = b.values().map(|v| v.length_squared()).sum();
    let both: f32 = b.iter().filter_map(|(k, v)| Some(a.get(k)?.dot(*v))).sum();
    if all > 0.0 { both / all } else { 0.0 }
}
/// Schlüssel für TOML
fn key(n: &str) -> String {
    let bare = !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { n.into() } else { Value::from(n).to_string() }
}
fn table(s: &Shape) -> String {
    let all: Vec<String> = s.iter().map(|(n, w)| format!("{} = {}", key(n), num(*w))).collect();
    format!("{{ {} }}", all.join(", "))
}
/// Bewegen Formen den Blick statt der Knochen?
fn by_shape(d: &Doc) -> bool {
    let x = &d.j["extensions"];
    let kind = x["VRM"]["firstPerson"]["lookAtTypeName"].as_str().or(x["VRMC_vrm"]["lookAt"]["type"].as_str());
    kind.is_some_and(|k| ["blendshape", "expression"].iter().any(|s| k.eq_ignore_ascii_case(s)))
}
/// `[eyes]`: gezeichnete Augen drehen sich nur wenige Grad, sonst kommt ihr Rand hervor
fn eyes(d: &Doc, by_shape: bool, bone: impl Fn(usize) -> Option<String>) -> String {
    if by_shape {
        return "[eyes]\nbones = [\"\", \"\"]         # shapes move the gaze, not bones\n".into();
    }
    let x = &d.j["extensions"];
    let (old, new) = (&x["VRM"]["firstPerson"], &x["VRMC_vrm"]["lookAt"]);
    let far = |names: [&str; 2]| {
        let v = &old[names[0]]["yRange"];
        let v = v.as_f64().or(new[names[1]]["outputScale"].as_f64())?;
        Some((v as f32).clamp(3.0, 60.0))
    };
    let inner = far(["lookAtHorizontalInner", "rangeMapHorizontalInner"]);
    let outer = far(["lookAtHorizontalOuter", "rangeMapHorizontalOuter"]);
    let mut t = String::new();
    let mut put = |k: &str, v: Option<f32>| v.iter().for_each(|v| writeln!(t, "{k} = {}", num(*v)).unwrap());
    put("yaw", inner.zip(outer).map(|(a, b)| (a + b) * 0.5).or(inner).or(outer));
    put("up", far(["lookAtVerticalUp", "rangeMapVerticalUp"]));
    put("down", far(["lookAtVerticalDown", "rangeMapVerticalDown"]));
    if let [Some(a), Some(b)] = super::eyes(d).map(|e| bone(e?))
        && [a.as_str(), b.as_str()] != ["eye_l", "eye_r"]
    {
        writeln!(t, "bones = [{}, {}]", Value::from(a), Value::from(b)).unwrap();
    }
    if t.is_empty() { t } else { format!("[eyes]                    # limits in degrees\n{t}") }
}
