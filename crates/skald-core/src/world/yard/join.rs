//! Gelenke zwischen Dingen, wie Szenen und Skripte sie beschreiben.
use crate::{
    phys::End,
    scene::JointDesc,
    world::{Things, World},
};
use anyhow::{Context, Result, bail};
use glam::{Quat, Vec3};

/// Lage eines Endes in der Welt
pub fn end_in(list: &Things, e: End) -> Option<(Vec3, Quat)> {
    if e.id == 0 {
        return Some((Vec3::ZERO, Quat::IDENTITY));
    }
    let t = &list[list.at(e.id)?];
    match (&t.char, e.bone) {
        (Some(c), Some(b)) => c.anim.global.get(b).map(|(q, p)| (*p, *q)),
        _ => Some((t.pos, t.rot)),
    }
}
impl World {
    /// `name`, `name/knochen` oder `#nummer`, leer = die Welt
    pub fn end(&self, s: &str) -> Result<End> {
        if s.is_empty() {
            return Ok(End::default());
        }
        // Dinge aus Prefabs tragen selbst einen Schrägstrich im Namen
        let whole = || (s, None);
        let split = s.rsplit_once('/').filter(|_| self.find(s).is_none());
        let (name, bone) = split.map_or_else(whole, |(n, b)| (n, Some(b)));
        let id = match name.strip_prefix('#').and_then(|n| n.parse().ok()) {
            Some(id) => id,
            None => self.find(name).with_context(|| format!("there is no entity named '{name}'"))?,
        };
        let Some(bone) = bone else { return Ok(End { id, bone: None }) };
        let c = self.get(id).and_then(|e| e.char.as_ref());
        let c = c.with_context(|| format!("'{name}' is not a character, it has no bone '{bone}'"))?;
        let bone = c.anim.rig.bone(bone).with_context(|| format!("'{name}' has no bone '{bone}'"))?;
        Ok(End { id, bone: Some(bone) })
    }
    pub fn end_at(&self, e: End) -> Option<(Vec3, Quat)> {
        end_in(&self.entities, e)
    }
    /// Nach dem Laden: Was an einem versetzten Ding hängt, hängt sofort dort, ohne dass sein Haken dorthin rast
    pub(crate) fn move_pegs(&mut self) {
        let Self { phys, entities, .. } = self;
        phys.pull_pegs(0.0, |e| end_in(entities, e));
    }
    pub fn join(&mut self, d: &JointDesc) -> Result<u32> {
        d.check()?;
        let (a, b) = (self.end(&d.a)?, self.end(&d.b)?);
        if a.id == 0 {
            bail!("a joint needs 'a', the thing that moves");
        }
        if a == b {
            bail!("a joint cannot connect '{}' with itself", d.a);
        }
        let mut d = std::borrow::Cow::Borrowed(d);
        let (mut a, mut b) = (a, b);
        if let Some((end, by)) = self.grip(a) {
            let d = d.to_mut();
            (a, d.at, d.axis) = (end, by.pos + by.rot * d.at, by.rot * d.axis);
        }
        if let Some((end, by)) = self.grip(b) {
            b = end;
            if let Some(to) = d.to {
                d.to_mut().to = Some(by.pos + by.rot * to);
            }
        }
        if a == b {
            bail!("the joint connects '{}' with '{}', which are one body already", d.a, d.b);
        }
        let gone = "the entity no longer exists";
        let (pa, pb) = (self.end_at(a).context(gone)?, self.end_at(b).context(gone)?);
        let id = self.phys.join(&d, a, pa, b, pb);
        if [a, b].iter().any(|e| !self.tree.is_active(e.id)) {
            self.rest_ties();
        }
        Ok(id)
    }
}
