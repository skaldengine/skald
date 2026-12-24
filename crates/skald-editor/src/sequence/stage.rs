//! Figuren, Dinge und Lampen zu einem Zeitpunkt der Zwischenszene, damit das Bild des Editors sie dort zeigt. Rechnet
//! wie `skald/cutscene/actor`. Sprache, Hände an Dingen und Formen des Gesichts gibt es erst im Spiel.
use super::{
    curve::{climb, ease, turn, value},
    cut::{Cut, Track, t, text},
    eval::{names, num, vec},
    rigs::Rail,
    set::split,
};
use crate::pose;
use glam::Vec3;
use skald_core::{
    tick::{Act, Hang, Staged, Steps},
    world::{Entity, World},
};
use skald_edit::{Value, json};

/// Was das Bild gerade zeigen soll, siehe `skald_core::tick::Stage`
#[derive(Clone, Default)]
pub struct Rehearsal {
    pub fresh: bool,
    pub steps: Steps,
}
/// Nach einem Sprung schwingen Gang und Überblendungen so lange ein, in so vielen Schritten
const WARM: (f32, usize) = (0.7, 14);
/// Weiter auseinander liegen zwei Bilder beim Abspielen nicht
const JUMP: f32 = 0.2;

/// Sekunden seit dem letzten Bild, wenn es von dort aus einfach weitergeht
fn flows(last: Option<f32>, time: f32) -> Option<f32> {
    last.map(|l| time - l).filter(|d| (0.0..JUMP).contains(d))
}
/// Von `last` (dem zuletzt gezeigten Zeitpunkt) nach `time`
pub fn rehearse(c: &Cut, w: &World, last: Option<f32>, time: f32) -> Rehearsal {
    match flows(last, time) {
        Some(d) => Rehearsal { fresh: false, steps: vec![(d, at(c, w, time))] },
        None => {
            let each = WARM.0 / WARM.1 as f32;
            let step = |i: usize| (each, at(c, w, (time - each * (WARM.1 - i) as f32).max(0.0)));
            Rehearsal { fresh: true, steps: (1..=WARM.1).map(step).collect() }
        }
    }
}
/// Zwischenstand einer Figur. Bei Aufnahmen und Blicken gilt, was zuletzt begann, egal in welcher Liste es steht
#[derive(Default)]
struct Now {
    s: Staged,
    looked: f32,
}
impl Now {
    /// Aufnahme eines Schlüssels, der zur Sekunde `since` der Szene kam. `""` beendet die laufende
    fn act(&mut self, k: &Value, since: f32, time: f32) {
        if k.get("clip").is_none() || self.s.clip.as_ref().is_some_and(|a| a.since > since) {
            return;
        }
        self.s.clip = Some(act(k, "clip", since, time));
    }
    fn look(&mut self, k: &Value, since: f32, w: &World) {
        let Some(v) = k.get("look").filter(|_| since >= self.looked) else { return };
        self.looked = since;
        self.s.look = match v.as_str() {
            Some(n) => w.find(split(n).0).map(Ok),
            None => pose::vec3(v).map(Err),
        };
    }
}
fn act(k: &Value, name: &str, since: f32, time: f32) -> Act {
    let speed = num(k, "speed").unwrap_or(1.0);
    Act {
        name: text(k, name).into(),
        since,
        t: num(k, "start").unwrap_or(0.0) + (time - since) * speed,
        fade: num(k, "fade").unwrap_or(0.3),
        speed,
        hold: k.get("hold").is_some_and(|h| h == true),
    }
}
/// Wie alles zur Zeit `time` steht, was in Spuren oder Einstellungen vorkommt
pub fn at(c: &Cut, w: &World, time: f32) -> Vec<Staged> {
    let mut all: Vec<Now> = vec![];
    let mut of = |name: &str| {
        let id = w.find(name)?;
        let i = all.iter().position(|n| n.s.id == id).unwrap_or_else(|| {
            all.push(Now { s: Staged { id, ..Default::default() }, looked: 0.0 });
            all.len() - 1
        });
        Some((i, w.get(id)?))
    };
    let mut todo = vec![];
    for k in c.tracks.iter().filter(|k| k.start <= time && ["actor", "light", "looks"].contains(&&k.kind[..])) {
        todo.extend(of(&k.who).map(|(i, e)| (i, e, k)));
    }
    let mut cues = vec![];
    for s in c.shots.iter().filter(|s| s.start <= time) {
        let own = s.list("anim").iter().chain(s.list("face"));
        for k in own.filter(|k| s.start + t(k) <= time) {
            cues.extend(of(text(k, "who")).map(|(i, _)| (i, s.start + t(k), k)));
        }
    }
    for (i, e, k) in todo {
        let n = &mut all[i];
        match k.kind.as_str() {
            "actor" => actor(n, w, e, k, time),
            _ => {
                for name in names(&k.keys) {
                    let v = value(&k.keys, &name, time - k.start, before(e, &name).as_ref());
                    n.s.values.extend(v.map(|v| (name, v)));
                }
            }
        }
    }
    cues.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (i, since, k) in cues {
        let n = &mut all[i];
        n.act(k, since, time);
        n.look(k, since, w);
        if let Some(m) = k.get("express").and_then(|m| m.as_str()) {
            n.s.mood = mood(m, k);
        }
    }
    for n in &mut all {
        n.s.clip.take_if(|a| a.name.is_empty());
    }
    all.into_iter().map(|n| n.s).collect()
}
fn mood(name: &str, k: &Value) -> Option<(String, f32)> {
    Some(name).filter(|n| !n.is_empty()).map(|n| (n.into(), num(k, "strength").unwrap_or(1.0)))
}
/// Was vor dem ersten Schlüssel gilt
fn before(e: &Entity, name: &str) -> Option<Value> {
    Some(match name {
        "glow" => json!(e.glow),
        "snow" => json!(e.snow),
        "wet" => json!(e.wet.max(e.soak[0])),
        "dirt" => json!(e.dirt),
        "dirt_color" => json!(e.dirt_color),
        "dissolve" => json!(e.dissolve),
        "tint" => json!(e.tint),
        "fire" => json!(e.fire.as_ref().map_or(0.0, |f| f.power)),
        "fire_tint" => json!(e.fire.as_ref().map_or([1.0; 3], |f| f.tint)),
        "power" => json!(e.light.as_ref().map_or(0.0, |l| l.strength())),
        "color" => json!(e.light.as_ref().and_then(|l| l.color).unwrap_or([1.0; 3])),
        _ => serde_json::to_value(e.light.as_ref()?).ok()?.get(name).filter(|v| !v.is_null())?.clone(),
    })
}
fn actor(n: &mut Now, w: &World, e: &Entity, k: &Track, time: f32) {
    let x = time - k.start;
    let way = way(k, e.pos, x);
    if let Some(p) = &way {
        (n.s.pos, n.s.vel) = (Some(p.pos), p.vel);
    }
    let own = yaw(&k.keys, x);
    let goes = way.as_ref().is_some_and(|p| p.vel.length() > 0.05);
    let turned = way.and_then(|p| p.yaw).filter(|_| e.char.is_some());
    n.s.yaw = if goes { turned.or(own) } else { own.or(turned) }.or(n.s.yaw);
    let three = |v: Value| serde_json::from_value::<[f32; 3]>(v).ok();
    n.s.rot = value(&k.keys, "rot", x, None).and_then(three).or(n.s.rot);
    n.s.size =
        value(&k.keys, "size", x, Some(&json!(e.scale.x))).and_then(|v| v.as_f64()).map(|v| v as f32).or(n.s.size);
    for v in k.keys.iter().take_while(|v| t(v) <= x) {
        let since = k.start + t(v);
        n.act(v, since, time);
        n.look(v, since, w);
        n.s.visible = v.get("visible").and_then(|v| v.as_bool()).or(n.s.visible);
        if let Some(b) = v.get("base").and_then(|b| b.as_str()) {
            n.s.base = Some(b.into());
        }
        if v.get("gesture").is_some() {
            n.s.gesture = Some(act(v, "gesture", since, time)).filter(|a| !a.name.is_empty());
        }
        if let Some(m) = v.get("mood").and_then(|m| m.as_str()) {
            n.s.mood = mood(m, v);
        }
        if let Some(on) = v.get("on").and_then(|o| o.as_str()) {
            let (name, bone) = split(on);
            let (at, tilt) = (vec(v, "offset").unwrap_or(Vec3::ZERO), vec(v, "tilt").unwrap_or(Vec3::ZERO));
            n.s.hang = w.find(name).map(|on| Hang { on, bone: bone.into(), at, tilt });
        }
    }
}
/// Eigene Drehung aus den Schlüsseln, auf dem kürzeren Weg herum
fn yaw(keys: &[Value], x: f32) -> Option<f32> {
    let own: Vec<&Value> = keys.iter().filter(|k| k.get("yaw").is_some()).collect();
    let i = own.partition_point(|k| t(k) <= x).checked_sub(1)?;
    let a = num(own[i], "yaw")?;
    let Some(b) = own.get(i + 1) else { return Some(a) };
    let k = super::curve::pace(b, (x - t(own[i])) / (t(b) - t(own[i])).max(1e-6));
    Some(turn(a, num(b, "yaw")?, k))
}
struct Going {
    pos: Vec3,
    vel: Vec3,
    /// Wohin der Weg führt oder zuletzt führte
    yaw: Option<f32>,
}
/// Wo auf ihrem Weg sie `x` Sekunden nach dem Beginn der Spur ist. `home`: ihr Platz in der Szene
fn way(k: &Track, home: Vec3, x: f32) -> Option<Going> {
    let start = json!({});
    let mut legs: Vec<Vec<(f32, Vec3, &Value)>> = vec![];
    for v in &k.keys {
        let Some(p) = vec(v, "pos") else { continue };
        let jump = v.get("jump").is_some_and(|j| j == true);
        if legs.is_empty() && !jump && t(v) > 0.0 {
            legs.push(vec![(0.0, home, &start)]);
        }
        match legs.last_mut().filter(|_| !jump) {
            Some(l) => l.push((t(v), p, v)),
            None => legs.push(vec![(t(v), p, v)]),
        }
    }
    let leg = legs.iter().rev().find(|l| l[0].0 <= x)?;
    let (times, points): (Vec<f32>, Vec<Vec3>) = leg.iter().map(|l| (l.0, l.1)).unzip();
    let (from, to) = (times[0], times[times.len() - 1]);
    let rail = Rail::new(&points)?;
    let far: Vec<f32> = (0..points.len()).map(|i| rail.mark(i)).collect();
    let at = |x: f32| rail.at(climb(&times, &far, |i| ease(leg[i].2), x) / rail.long().max(1e-3));
    let d = 0.05;
    let vel = if x < to { (at((x + d).min(to)) - at((x - d).max(from))) / (2.0 * d) } else { Vec3::ZERO };
    let last = x.min(to);
    let way = at(last) - at((last - 0.3).max(from));
    let course = if vel.length() > 0.05 { vel } else { way };
    let yaw = (course.with_y(0.0).length() > 0.02).then(|| (-course.x).atan2(-course.z).to_degrees());
    Some(Going { pos: at(x), vel: vel.with_y(0.0), yaw })
}

#[cfg(test)]
mod tests {
    use super::super::cut::tests::project;
    use super::*;
    fn track(text: &str) -> Track {
        let (_d, p) = project(text);
        Cut::read(&p, "cutscenes/a.toml").tracks.remove(0)
    }
    #[test]
    fn someone_walks_to_be_there_on_time() {
        let k = track(
            "[[track]]\nkind = \"actor\"\nwho = \"a\"\nkey = [{ t = 2, pos = [4, 0, 0] }, { t = 3, pos = [6, 0, 0] }, \
             { t = 5, pos = [0, 0, 9], jump = true }]\n",
        );
        let at = |x: f32| way(&k, Vec3::ZERO, x).unwrap();
        assert!(at(0.0).pos.length() < 1e-3 && at(2.0).pos.distance(Vec3::X * 4.0) < 0.05, "{}", at(2.0).pos);
        assert!(at(1.0).vel.x > 1.0 && (at(1.0).yaw.unwrap() + 90.0).abs() < 1.0);
        assert!((at(4.0).pos.x - 6.0).abs() < 1e-3 && at(4.0).vel == Vec3::ZERO, "she waits");
        assert_eq!((at(5.0).pos, at(5.0).yaw), (Vec3::Z * 9.0, None));
    }
    #[test]
    fn a_turn_takes_the_short_way() {
        let k = [json!({ "t": 0, "yaw": 170 }), json!({ "t": 2, "yaw": -170, "ease": "linear" })];
        assert!((yaw(&k, 1.0).unwrap() - 180.0).abs() < 1e-3);
        assert_eq!((yaw(&k, 5.0), yaw(&k[1..], 1.0)), (Some(-170.0), None));
    }
    #[test]
    fn a_jump_in_time_starts_afresh() {
        assert!([(None, 3.0), (Some(3.0), 2.9), (Some(1.0), 3.0)].iter().all(|(l, t)| flows(*l, *t).is_none()));
        assert!(flows(Some(3.0), 3.02).is_some() && flows(Some(3.0), 3.0) == Some(0.0));
    }
}
