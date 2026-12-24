//! Gewässer in ein anderes Koordinatensystem bringen, mit Zuläufen, Räumen und dem gerechneten Teil.
use super::{Spot, round, short, vec3};
use crate::{ThingId, Value, json, project::Project};
use anyhow::Result;
use glam::DVec3;
use skald_render::SpringDesc;

impl Spot {
    fn river(&self, q: &Value) -> Option<Value> {
        let p = self.point(vec3(q)?);
        Some(json!([round(p.x), round(p.y), round(p.z), round(q.get(3)?.as_f64()? * self.scale)]))
    }
    /// Kanten in x und z. Ein See liegt immer gerade in der Welt: Eine Vierteldrehung vertauscht sie
    fn sides(&self, v: &Value) -> Option<Value> {
        let quarter = (self.deg[0] / 90.0).round();
        let across = (self.deg[0] - quarter * 90.0).abs() < 1.0 && quarter as i64 % 2 != 0;
        let (x, z) = (v.get(0)?.as_f64()?, v.get(1)?.as_f64()?);
        let (x, z) = if across { (z, x) } else { (x, z) };
        Some(json!([round(x * self.scale), round(z * self.scale)]))
    }
}
impl Project {
    pub(super) fn carry_water(&mut self, id: ThingId, s: &Spot) -> Result<()> {
        let list = |v: &Value, f: &dyn Fn(&Value) -> Option<Value>| -> Value {
            v.as_array().into_iter().flatten().filter_map(f).collect()
        };
        for k in ["top", "bottom"] {
            if let Some(y) = self.get(id, k).and_then(|v| v.as_f64()) {
                self.set(id, k, json!(round(s.pos.y + y * s.scale)))?;
            }
        }
        if let Some(v) = self.get(id, "path") {
            return self.set(id, "path", list(&v, &|q| s.river(q)));
        }
        self.carry_point(id.into(), "pos", s)?;
        for k in ["size", "sim.size"] {
            if let Some(v) = self.get(id, k).and_then(|v| s.sides(&v)) {
                self.set(id, k, v)?;
            }
        }
        if let Some(v) = self.get(id, "sim.center") {
            self.set(id, "sim.center", s.flat(&v))?;
        }
        if let Some(v) = self.get(id, "fill") {
            self.set(id, "fill", list(&v, &|p| Some(short(s.point(vec3(p)?)))))?;
        }
        if s.turns() && self.get(id, "swell").is_some() {
            let dir = self.value(id, "swell.dir").and_then(|v| v.as_f64()).unwrap_or(0.0);
            self.set(id, "swell.dir", json!(round(dir - s.deg[0])))?;
        }
        let n = self.get(id, "springs").and_then(|v| Some(v.as_array()?.len())).unwrap_or(0);
        for k in (0..n).map(|n| format!("springs.{n}")) {
            let at = self.get(id, &format!("{k}.pos")).as_ref().and_then(vec3).unwrap_or(DVec3::ZERO);
            self.set(id, &format!("{k}.pos"), short(s.point(at)))?;
            if let Some(v) = self.get(id, &format!("{k}.vel")).as_ref().and_then(vec3) {
                self.set(id, &format!("{k}.vel"), short(s.rot * v))?;
            }
        }
        self.grow_each(id, "springs", &[("radius", SpringDesc::default().radius)], s)
    }
}
