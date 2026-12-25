use crate::{
    phys::End,
    scene::SceneDesc,
    world::{Attach, AttachTo, World},
};
use anyhow::{Context, Result};
use glam::Vec3;

impl World {
    pub(in crate::world) fn furnish_prefab_yard(&mut self, s: &SceneDesc, things: &[u32], root: u32) -> Result<()> {
        let (o, q) = self.end_at(End { id: root, bone: None }).context("the prefab is gone")?;
        let own = |n: &str| s.entity.iter().position(|e| !n.is_empty() && e.name == n).map(|i| things[i]);
        let of = |n: &str| {
            if n.is_empty() {
                return format!("#{root}");
            }
            let limb = || n.rsplit_once('/').and_then(|(n, bone)| Some(format!("#{}/{bone}", own(n)?)));
            own(n).map(|id| format!("#{id}")).or_else(limb).unwrap_or_else(|| n.into())
        };
        let local = |n: &str, at: Vec3| if n.is_empty() { q.inverse() * (at - o) } else { at };
        for r in &s.rope {
            let mut r = r.clone();
            (r.from, r.to) = (local(&r.a, r.from), local(&r.b, r.to));
            (r.a, r.b) = (of(&r.a), of(&r.b));
            self.rope(&r).with_context(|| format!("rope '{}'", r.name))?;
        }
        for j in &s.joint {
            let mut j = j.clone();
            j.to = j.to.map(|t| local(&j.b, t));
            j.b = of(&j.b);
            if !j.a.is_empty() {
                j.a = of(&j.a);
            }
            self.join(&j).with_context(|| format!("joint '{}'", j.name))?;
        }
        for v in &s.vehicle {
            let mut v = v.clone();
            if !v.body.is_empty() {
                v.body = of(&v.body);
            }
            self.vehicle(v.clone()).with_context(|| format!("vehicle '{}'", v.name))?;
        }
        for v in &s.volume {
            self.volume(v.clone())?;
            self.yard.volumes.last_mut().unwrap().on = Some((root, o, q));
        }
        for c in &s.cloth {
            let mut c = c.clone();
            c.pin.iter_mut().for_each(|p| p.to = of(&p.to));
            let id = self.hang(&c).with_context(|| format!("cloth '{}'", c.name))?;
            let solid = self.cloths.list.get(&id).is_none_or(|c| c.weave.desc.solid);
            let to_root = self.get(root).unwrap().xform().inverse();
            if let Some(e) = self.get_mut(id).filter(|_| !solid && !c.pin.is_empty()) {
                e.attach = Some(Attach { parent: root, to: AttachTo::Root, local: to_root * e.xform() });
            }
        }
        Ok(())
    }
}
