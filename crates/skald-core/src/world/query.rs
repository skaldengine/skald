use super::{CHAR, Entity, LOOSE, World, lights::aim};
use crate::{input::Bits, phys::Ground, scene::LightDesc};
use glam::{Mat4, Vec3};
use serde_json::{Value, json};
use skald_render::Shape;

impl World {
    pub(crate) fn census(&self) -> (usize, u32) {
        (self.entities.len(), self.next)
    }
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let soil = || self.height.as_ref().map(|h| h.at(x, z));
        let Some(road) = self.on_road(x, z) else { return soil().unwrap_or(0.0) };
        let hollow = self.height.as_ref().is_some_and(|h| h.open(x, z));
        if hollow { road } else { soil().map_or(road, |y| y.max(road)) }
    }
    pub fn below(&self, x: f32, z: f32, y: f32) -> Ground {
        self.phys.footing(self.height.as_deref(), 0).top(x, z, y + 0.01, 1e4)
    }
    pub fn deck(&self, p: Vec3) -> Option<Vec3> {
        let g = self.phys.footing(self.height.as_deref(), 0).top(p.x, p.z, p.y + 0.3, 3.3);
        (g.entity != 0).then_some(Vec3::new(p.x, g.y, p.z))
    }
    pub fn pressed(&self, bit: Bits) -> bool {
        self.input.down & bit != 0 && self.last_down & bit == 0
    }
    pub fn near(&self, p: Vec3, far: f32, what: Option<&str>) -> Vec<u32> {
        let mut all: Vec<(f32, u32)> = vec![];
        let mut add = |e: &Entity| {
            let d = e.pos.distance_squared(p);
            let meant = || what.is_none_or(|t| e.is_called(t) || e.model == t || e.tags.iter().any(|x| x == t));
            if d <= far * far && meant() {
                all.push((d, e.id));
            }
        };
        match what {
            None => self.entities.of(CHAR | LOOSE).for_each(&mut add),
            Some(t) => self.entities.called(t).for_each(&mut add),
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|d| d.1).collect()
    }
    pub fn seconds(&self) -> f64 {
        (self.time * 1e3).round() / 1e3
    }
    pub fn query(&self, filter: &str) -> Value {
        let wanted = |e: &&Entity| {
            !e.name.is_empty()
                && (filter.is_empty()
                    || self.path_of(e.id).contains(filter)
                    || e.model.contains(filter)
                    || e.tags.iter().any(|t| t == filter))
        };
        let e: Vec<_> = self.entities.iter().filter(wanted).map(|e| self.describe(e)).collect();
        let (b, c) = self.phys.count();
        let lamps: Vec<_> = self.places().flat_map(|s| &s.light).collect();
        let mut j = json!({
            "scene": self.scene_name,
            "time": self.seconds(),
            "camera": { "pos": round(self.cam.pos), "target": round(self.cam.target), "fov": self.cam.fov },
            "fade": self.fade,
            "entities": e,
            "counts": {
                "entities": self.entities.len(), "copies": self.copies(None, None, 0.0),
                "particles": self.fx.count(), "decals": self.decal_count(),
                "bodies": b, "colliders": c, "lights": lamps.len(),
            },
            "store": self.store,
        });
        if filter == "lights" {
            j["lights"] = lamps.iter().map(|l| shape(l, &Mat4::IDENTITY)).collect();
        }
        j
    }
    pub fn copies(&self, model: Option<&str>, at: Option<Vec3>, radius: f32) -> usize {
        let near = |p: [f32; 3]| at.is_none_or(|a| a.distance(p.into()) <= radius);
        let one = |f: &skald_render::Field| {
            let kind = |k: u16| model.is_none_or(|m| f.looks.models[k as usize] == m);
            f.seeds.iter().filter(|s| s.scale > 0.0 && kind(s.kind) && near(s.pos)).count()
        };
        self.fields.iter().map(|f| one(f)).sum()
    }
    fn describe(&self, e: &Entity) -> Value {
        let mut j = json!({
            "id": e.id,
            "name": e.name,
            "model": e.model,
            "pos": round(e.pos),
            "visible": e.visible,
            "distance": (e.pos.distance(self.cam.pos) as f64 * 100.0).round() / 100.0,
        });
        let path = self.path_of(e.id);
        if path != e.name {
            j["path"] = path.into();
        }
        if let Some(f) = self.whence(e) {
            j["file"] = f.into();
        }
        if let Some(c) = &e.char {
            j["yaw"] = c.yaw.rem_euclid(360.0).round().into();
            j["velocity"] = json!(round(c.vel));
            let clip = c.anim.current().map(|(n, t, l)| json!({ "name": n, "t": t, "length": l }));
            j["animation"] = clip.unwrap_or("idle".into());
            j["grounded"] = c.grounded.into();
            if let Some(g) = self.get(c.stance.on) {
                j["ground"] = if g.name.is_empty() { g.model.as_str() } else { g.name.as_str() }.into();
            }
            j["attacking"] = c.attack.is_some().into();
        }
        if let Some(l) = &e.light {
            j["light"] = shape(l, &e.xform());
        }
        if e.dissolve > 0.0 {
            j["dissolve"] = e.dissolve.into();
        }
        j
    }
}
fn shape(l: &LightDesc, x: &Mat4) -> Value {
    let (pos, dir) = aim(l, x);
    let mut j = json!({ "kind": l.kind, "pos": round(pos), "range": l.range, "power": l.strength(), "unit": l.unit });
    if l.shape() != Shape::Point && l.shape() != Shape::Mesh || l.cone().is_some() {
        j["dir"] = json!(round(dir));
    }
    if let Some([inner, outer]) = l.cone() {
        (j["inner"], j["outer"]) = (inner.into(), outer.into());
    }
    match l.shape() {
        Shape::Rect => j["size"] = json!(l.size),
        Shape::Disc | Shape::Tube => j["size"] = l.size[0].into(),
        _ => j["radius"] = l.radius.into(),
    }
    j
}
fn round(v: Vec3) -> [f64; 3] {
    [v.x, v.y, v.z].map(|x| (x as f64 * 1000.0).round() / 1000.0)
}
