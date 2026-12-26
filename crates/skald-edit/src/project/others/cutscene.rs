use super::super::Project;
use crate::{ThingId, Value};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::json;
use skald_core::scene::ShotDesc;

const LEAST: f64 = 0.05;
const LENGTH: f64 = 3.0;

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub pos: [f64; 3],
    pub look: [f64; 3],
    pub fov: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Start,
    End,
    Key(usize),
}
struct Shot {
    id: ThingId,
    start: f64,
    secs: f64,
    flies: bool,
}

impl View {
    fn pos(&self) -> Value {
        json!(self.pos.map(|v| near(v, 100.0)))
    }
    fn look(&self) -> Value {
        json!(self.look.map(|v| near(v, 100.0)))
    }
    fn fov(&self) -> Option<Value> {
        self.fov.map(|v| short(near(v, 10.0)))
    }
    fn after(&self, time: &str, at: f64, pos: &str) -> Value {
        let all = [(time, Some(short(near(at, 100.0)))), (pos, Some(self.pos())), ("look", Some(self.look()))];
        let all = all.into_iter().chain([("fov", self.fov())]);
        Value::Object(all.filter_map(|(key, value)| Some((key.to_string(), value?))).collect())
    }
}
impl Project {
    pub fn set_view(&mut self, id: ThingId, at: f64, view: &View) -> Result<Set> {
        let v = self.values(id).cloned().context("the shot does not exist any more")?;
        ensure!(v.get("rig").is_none(), "this shot moves on a rig. Change its numbers, or add another shot");
        let keys = v.get("key").and_then(Value::as_array).cloned().unwrap_or_default();
        let label = if keys.is_empty() { "Set the view of a shot" } else { "Set a camera key" };
        let set = self.edit(label, |p| {
            if keys.is_empty() { p.view_of_shot(id, &v, at, view) } else { p.key_of_flight(id, &keys, at, view) }
        })?;
        self.typed::<ShotDesc>(id)?;
        Ok(set)
    }
    fn view_of_shot(&mut self, id: ThingId, v: &Value, at: f64, view: &View) -> Result<Set> {
        let first = at <= seconds(v, "time") * 0.5;
        let names = if first { ["from", "look", "fov"] } else { ["to", "look_to", "fov_to"] };
        self.set(id, names[0], view.pos())?;
        if !v.get("look").is_some_and(Value::is_string) {
            self.set(id, names[1], view.look())?;
        }
        if let Some(fov) = view.fov().filter(|_| v.get("lens").is_none()) {
            self.set(id, names[2], fov)?;
        }
        Ok(if first { Set::Start } else { Set::End })
    }
    fn key_of_flight(&mut self, id: ThingId, keys: &[Value], at: f64, view: &View) -> Result<Set> {
        let times: Vec<f64> = keys.iter().map(|k| seconds(k, "t")).collect();
        if let Some(i) = times.iter().position(|t| (t - at).abs() < LEAST) {
            for (key, value) in [("pos", Some(view.pos())), ("look", Some(view.look())), ("fov", view.fov())] {
                if let Some(value) = value {
                    self.set(id, &format!("key.{i}.{key}"), value)?;
                }
            }
            return Ok(Set::Key(i));
        }
        let nr = times.iter().take_while(|t| **t < at).count();
        self.insert_item(id, "key", nr, view.after("t", at, "pos"))?;
        Ok(Set::Key(nr))
    }
    pub(crate) fn cutscene_key(&mut self, name: &str, at: Option<f64>, new: bool, view: &View) -> Result<Value> {
        let fits = |c: char| c.is_alphanumeric() || "_-".contains(c);
        ensure!(!name.is_empty() && name.chars().all(fits), "the name of a cutscene has only letters, digits, _ and -");
        let file = format!("cutscenes/{name}.toml");
        let fresh = !self.has(&file);
        if fresh {
            self.create(&file)?
        } else {
            self.open(&file)?
        }
        let shots = self.shots(&file);
        let end = shots.last().map_or(0.0, |s| s.start + s.secs);
        if new || shots.is_empty() {
            ensure!(
                at.is_none_or(|at| (at - end).abs() < LEAST),
                "a new shot begins where the last one ends, at {} s. Leave out --at",
                near(end, 100.0)
            );
            self.add_table(&file, "shot", true, view.after("time", LENGTH, "from"))?;
            return Ok(said(name, shots.len(), Set::Start, end, end + LENGTH));
        }
        let length = near(end, 100.0);
        let at = at.with_context(|| {
            format!("say when with --at, {file} lasts {length} s. --new adds another shot that begins with this view")
        })?;
        ensure!(at >= 0.0, "--at has to be 0 or more");
        let nr = shots.iter().rposition(|s| s.start <= at + LEAST * 0.5).unwrap_or(0);
        let shot = &shots[nr];
        let local = (at - shot.start).max(0.0);
        let local = if nr + 1 < shots.len() { local.min(shot.secs) } else { local };
        if local > shot.secs + LEAST && !shot.flies {
            bail!(
                "{file} is over at {length} s. --new adds another shot that begins with this view, and 'time' in its \
                 [[shot]] makes the last one longer"
            );
        }
        let set = self.set_view(shot.id, local, view).map_err(|e| anyhow!("{file}, shot {}: {e:#}", nr + 1))?;
        let end = self.shots(&file).last().map_or(end, |s| s.start + s.secs);
        Ok(said(name, nr, set, at, end))
    }
    fn shots(&self, file: &str) -> Vec<Shot> {
        let (mut out, mut start) = (vec![], 0.0);
        for i in self.list(file).iter().filter(|i| i.key == "shot") {
            let Some(v) = self.values(i.id) else { continue };
            let last = v.get("key").and_then(Value::as_array).and_then(|k| k.last()).map(|k| seconds(k, "t"));
            let secs = last.unwrap_or_else(|| seconds(v, "time")).max(0.0);
            out.push(Shot { id: i.id, start, secs, flies: last.is_some() });
            start += secs + seconds(v, "fade_out");
        }
        out
    }
}
fn said(name: &str, shot: usize, set: Set, at: f64, end: f64) -> Value {
    let what = match set {
        Set::Start => "its start".to_string(),
        Set::End => "its end".to_string(),
        Set::Key(nr) => format!("key {}", nr + 1),
    };
    json!({
        "cutscene": name, "shot": shot + 1, "set": what, "at": short(near(at, 100.0)), "seconds": short(near(end, 100.0)),
    })
}
fn seconds(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
fn near(v: f64, n: f64) -> f64 {
    (v * n).round() / n + 0.0
}
fn short(v: f64) -> Value {
    if v == v.trunc() { json!(v as i64) } else { json!(v) }
}
