//! Einen gezogenen Punkt in den Text schreiben, so wie er dort steht.
use super::{Dot, Means, beside};
use crate::{
    pose,
    viewport::ways::{Rows, short},
};
use anyhow::Result;
use glam::Vec3;
use skald_edit::{Project, Value, json};

/// Wie gezogen wurde
#[derive(Clone, Copy, Debug)]
pub struct How {
    /// Ein neuer Punkt dahinter
    pub new: bool,
    /// Ein Punkt auf dem Boden wurde angehoben und bekommt eine eigene Höhe
    pub lift: bool,
}

/// `ground`: Höhe des Bodens in der Welt
pub fn write(p: &mut Project, d: &Dot, to: Vec3, how: How, ground: &dyn Fn(f32, f32) -> f32) -> Result<()> {
    match &d.means {
        Means::Point => point(p, d, to, how.new),
        Means::Row(r, line) => {
            let y = r.tall() && (!d.flat || how.lift);
            let own = if r.above { to - Vec3::Y * ground(to.x, to.z) } else { to };
            let old = text(p, d, r);
            let new = if how.new { r.add(&old, *line, own, y) } else { r.put(&old, *line, own, y) };
            p.set(d.item, r.key, json!(new))
        }
        Means::Reach(from) => {
            let r = (to - *from).with_y(0.0).length().max(0.1);
            p.set(d.item, &d.path, number(r))
        }
        Means::Along(road) => {
            let Some(at) = road.place(to) else { return Ok(()) };
            let mut s = beside::turned(road, at.s);
            let from = p.get(d.item, "from").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            // Über Start und Ziel hinweg zählt es weiter
            if d.path == "to" && s < from && road.desc.closed {
                s += road.len;
            }
            p.set(d.item, &d.path, number(s))
        }
    }
}
/// Aus seiner Liste nehmen
pub fn remove(p: &mut Project, d: &Dot) -> Result<()> {
    match &d.means {
        Means::Row(r, line) => {
            let left = Rows::remove(&text(p, d, r), *line);
            p.set(d.item, r.key, json!(left))
        }
        _ => p.unset(d.item, &d.path),
    }
}
fn text(p: &Project, d: &Dot, r: &Rows) -> String {
    p.get(d.item, r.key).and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}
/// Nicht mehr Stellen als nötig, `12.0` bleibt eine Zahl mit Komma
fn number(v: f32) -> Value {
    json!(short(v).parse::<f64>().unwrap_or(v as f64))
}
fn point(p: &mut Project, d: &Dot, to: Vec3, new: bool) -> Result<()> {
    let own = pose::round(d.axes.inverse().transform_point3(to), 1000.0);
    let old = p.get(d.item, &d.path).unwrap_or(json!([0, 0, 0]));
    let mut v = old.as_array().cloned().unwrap_or_default();
    v.resize(v.len().max(if d.flat { 2 } else { 3 }), json!(0));
    if d.flat {
        (v[0], v[1]) = (own[0].clone(), own[2].clone());
    } else {
        (0..3).for_each(|k| v[k] = own[k].clone());
    }
    match d.path.rsplit_once('.').and_then(|(l, n)| Some((l, n.parse::<usize>().ok()?))).filter(|_| new) {
        Some((list, n)) => p.insert_item(d.item.thing, list, n + 1, Value::Array(v)),
        None => p.set(d.item, &d.path, Value::Array(v)),
    }
}
