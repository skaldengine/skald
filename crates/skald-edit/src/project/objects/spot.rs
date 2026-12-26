use super::{
    Entry, Outline,
    values::{Full, usual},
};
use crate::{
    Value, json,
    project::{
        Project,
        carry::{angles, degrees, round, turn, vec3},
    },
    schema::equal,
};
use anyhow::Result;
use glam::{DQuat, DVec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Stand {
    pub pos: DVec3,
    pub deg: DVec3,
    pub scale: DVec3,
}
impl Default for Stand {
    fn default() -> Self {
        Self { pos: DVec3::ZERO, deg: DVec3::ZERO, scale: DVec3::ONE }
    }
}
fn upright(deg: DVec3) -> bool {
    deg.y == 0.0 && deg.z == 0.0
}
fn flat(deg: DVec3) -> bool {
    deg.x == 0.0 && deg.y == 0.0
}
impl Stand {
    pub fn of(full: &Full) -> Self {
        let get = |key: &str| full.own.get(key);
        let scale = get("scale").and_then(|v| match v {
            Value::Array(list) if list.len() == 2 => Some(DVec3::new(list[0].as_f64()?, list[1].as_f64()?, 1.0)),
            Value::Array(_) => vec3(v),
            _ => v.as_f64().map(DVec3::splat),
        });
        Self {
            pos: get("pos").and_then(vec3).unwrap_or_default(),
            deg: get("rot").and_then(angles).unwrap_or_default(),
            scale: scale.unwrap_or(DVec3::ONE),
        }
    }
    fn turn(&self) -> DQuat {
        turn(self.deg.to_array())
    }
    pub fn point(&self, local: DVec3) -> DVec3 {
        self.pos + self.turn() * (self.scale * local)
    }
    pub fn below(&self, local: &Self) -> Self {
        let deg = match () {
            _ if upright(self.deg) => local.deg + self.deg,
            _ if flat(self.deg) && flat(local.deg) => local.deg + self.deg,
            _ => DVec3::from_array(degrees(self.turn() * local.turn())),
        };
        Self { pos: self.point(local.pos), deg, scale: self.scale * local.scale }
    }
    pub fn seen_from(&self, parent: &Self) -> Self {
        let back = parent.turn().inverse();
        let shrink = DVec3::from_array(parent.scale.to_array().map(|s| if s == 0.0 { 0.0 } else { 1.0 / s }));
        let deg = match () {
            _ if upright(parent.deg) => self.deg - parent.deg,
            _ if flat(parent.deg) && flat(self.deg) => self.deg - parent.deg,
            _ => DVec3::from_array(degrees(back * self.turn())),
        };
        Self { pos: back * (self.pos - parent.pos) * shrink, deg, scale: self.scale * shrink }
    }
    pub fn values(&self) -> [(&'static str, Value); 3] {
        let near = |v: f64| round(if v > 180.0 || v < -180.0 { v - 360.0 * (v / 360.0).round() } else { v });
        let scale = self.scale.to_array().map(round);
        let scale = if scale.iter().all(|s| *s == scale[0]) { json!(scale[0]) } else { json!(scale) };
        [
            ("pos", json!(self.pos.to_array().map(round))),
            ("rot", json!(self.deg.to_array().map(near))),
            ("scale", scale),
        ]
    }
}
pub(super) fn like(old: Option<&Value>, new: Value) -> Value {
    let zero = |v: &Value| v.as_f64() == Some(0.0);
    match (old, new.as_array().map(Vec::as_slice)) {
        (Some(Value::Array(old)), Some([x, y, z])) if old.len() == 2 && zero(z) => json!([x, y]),
        (Some(Value::Number(_)), Some([x, y, z])) if zero(x) && zero(y) => z.clone(),
        _ => new,
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct World {
    pub stand: Stand,
    pub carried: bool,
    pub ground: bool,
}
impl Project {
    pub(crate) fn world(&self, outline: &Outline, at: Option<usize>) -> World {
        let mut chain = vec![];
        let mut next = at;
        while let Some(i) = next {
            chain.push(self.full(&outline.all[i]));
            next = outline.all[i].parent;
        }
        chain.iter().rev().fold(World::default(), |above, full| World {
            stand: above.stand.below(&Stand::of(full)),
            carried: above.carried || full.own.contains_key("at"),
            ground: above.ground || full.own.get("ground") == Some(&json!(true)),
        })
    }
    pub(super) fn stay(&mut self, entry: &Entry, from: &World, to: &World) -> Result<Option<String>> {
        let full = self.full(entry);
        let own = Stand::of(&full);
        if entry.lost {
            return Ok(Some(format!("'{}' had no parent, its place is kept as it is written", entry.shown())));
        }
        if from.carried || to.carried || full.own.contains_key("at") {
            return Ok(Some(format!("'{}' hangs on a figure, its place is kept as it is written", entry.shown())));
        }
        let mut new = from.stand.below(&own).seen_from(&to.stand);
        let ground = full.own.get("ground") == Some(&json!(true));
        if ground {
            new.pos.y = own.pos.y;
        }
        for ((key, value), (_, old)) in new.values().into_iter().zip(own.values()) {
            if value != old {
                let value = like(full.own.get(key), value);
                let (layer, way) = (entry.layers[0].clone(), [key.to_string()]);
                let plain = entry.layers.len() == 1 && usual(&self.components, &way).is_some_and(|u| equal(&u, &value));
                if plain {
                    self.unset_way(entry, &layer, &way)?;
                } else {
                    self.put_value(entry, &layer, &way, value)?;
                }
            }
        }
        let unsure = !ground && from.ground != to.ground;
        let text =
            || format!("the terrain below the parents was not counted, look at the height of '{}'", entry.shown());
        Ok(unsure.then(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_parent_changes_only_what_it_has_to() {
        let car = Stand { pos: DVec3::new(4.0, 0.0, -12.0), deg: DVec3::new(90.0, 0.0, 0.0), scale: DVec3::splat(2.0) };
        let flag = Stand { pos: DVec3::new(4.0, 2.8, -13.0), deg: DVec3::new(100.0, 5.0, 7.0), ..Default::default() };
        let local = flag.seen_from(&car);
        let [pos, rot, scale] = local.values().map(|v| v.1);
        assert_eq!((rot, scale), (json!([10.0, 5.0, 7.0]), json!(0.5)));
        assert_eq!(pos, json!([0.5, 1.4, 0.0]));
        assert_eq!(car.below(&local).values(), flag.values());
        let tilted = Stand { deg: DVec3::new(20.0, -40.0, 10.0), ..car };
        assert_eq!(tilted.below(&flag.seen_from(&tilted)).values(), flag.values());
    }
}
