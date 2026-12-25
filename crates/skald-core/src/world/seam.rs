//! Naht zwischen zwei Szenen: Figuren, Teilchen und Kamera wandern ohne Schnitt in die nächste Welt hinüber.
use super::{AudioCmd, Body, Entity, Mount, World, tree::Stage};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use std::sync::Arc;

/// Szenenwechsel, den ein Skript angefordert hat
#[derive(Clone, Debug)]
pub struct Goto {
    pub scene: String,
    /// Ohne Schnitt, siehe [`Seam`]
    pub seam: Option<Seam>,
    /// Geladener Spielstand statt des jetzigen
    pub store: Option<serde_json::Map<String, serde_json::Value>>,
}
/// Nahtloser Wechsel: Was an der Stelle `p` steht, steht danach bei `p + shift`
#[derive(Clone, Debug)]
pub struct Seam {
    pub shift: Vec3,
    /// Namen der Dinge, die mitkommen
    pub carry: Vec<String>,
    /// Was das Skript der nächsten Szene als `world.arrival` bekommt
    pub data: serde_json::Value,
}
/// Was der Renderer nach einem nahtlosen Wechsel nachziehen muss
#[derive(Clone, Debug)]
pub struct Moved {
    pub shift: Vec3,
    /// Alte und neue Nummer der Figuren
    pub ids: Vec<(u32, u32)>,
}

impl World {
    /// Aus der alten Welt übernehmen, was der nahtlose Wechsel verlangt. Sie ist danach nicht mehr zu gebrauchen.
    pub fn take_over(&mut self, old: &mut World, s: &Seam) -> Result<()> {
        // Zuerst alle Namen: Stimmt einer nicht, ist die alte Welt noch heil
        let mut ids = vec![];
        for n in &s.carry {
            let from = old.find(n).with_context(|| format!("carry: there is nothing called '{n}' in this scene"))?;
            let to = self
                .find(n)
                .with_context(|| format!("carry: scenes/{}.toml has no entity called '{n}'", self.scene_name))?;
            let kind = |w: &World, id: u32| w.get(id).and_then(|e| e.char.as_ref()).map(|c| c.name.clone());
            let (was, is) = (kind(old, from), kind(self, to));
            ensure!(was == is, "carry: '{n}' is a different character in the next scene ({was:?} and {is:?})");
            ids.push((from, to));
        }
        for &(from, to) in &ids {
            self.inherit(old, from, to, s.shift);
        }
        for k in 0..ids.len() {
            self.hand_over(old, ids[k], s.shift, &mut ids);
        }
        self.tie(old, &ids);
        ids.iter().for_each(|i| self.arrived(old, *i));
        ids.iter().for_each(|i| self.fires.inherit(&mut old.fires, i.0, i.1));
        self.keys.inherit(&mut old.keys, &ids);
        (self.cam, self.cut, self.fade) = (old.cam, false, old.fade);
        self.cam.pos += s.shift;
        self.cam.target += s.shift;
        self.take_eye(old, s.shift.truncate());
        self.panes = std::mem::take(&mut old.panes);
        for (c, _) in &mut self.panes.more {
            (c.pos, c.target) = (c.pos + s.shift, c.target + s.shift);
        }
        self.panes.unseen.clear();
        self.match_eyes();
        (self.shake, self.last_down, self.seat_last) = (old.shake, old.last_down, old.seat_last);
        self.input = std::mem::take(&mut old.input);
        self.lead = old.time + old.lead;
        self.moods.inherit(&old.moods);
        self.shades.all = old.shades.all.clone();
        self.shades.waters = old.shades.waters.clone();
        if self.scene.weather.is_some() && old.scene.weather.is_some() {
            self.weather.take_over(&old.weather, s.shift);
        } else {
            self.weather.go_on(&old.weather);
        }
        if let (Some(a), Some(b)) = (&mut self.scene.sky, &old.scene.sky) {
            (a.time, a.day) = (b.time, b.day);
        }
        self.fx.inherit(&mut old.fx, s.shift);
        self.audio.append(&mut old.audio);
        self.audio.push(AudioCmd::Pass { shift: s.shift, ids: ids.clone() });
        self.arrival = Some(s.data.clone());
        self.moved = Some(Moved { shift: s.shift, ids });
        Ok(())
    }
    /// Zustand eines Dings auf sein Gegenstück übertragen
    fn inherit(&mut self, old: &mut World, from: u32, to: u32, shift: Vec3) {
        let (Some(a), Some(b)) = (old.get_mut(from), self.get_mut(to)) else { return };
        std::mem::swap(&mut b.char, &mut a.char);
        if let Some(c) = &mut b.char {
            c.shift(shift);
        }
        b.model = std::mem::take(&mut a.model);
        b.go_on(a);
        b.dress(a);
        b.place(a, shift);
    }
    /// Was am Ding hängt, und was daran wieder hängt: Gleichnamiges übernehmen, Zusätzliches mitbringen, Abgelegtes
    /// weglassen. `ids`: alles, was schon da ist
    fn hand_over(&mut self, old: &World, (from, to): (u32, u32), shift: Vec3, ids: &mut Vec<(u32, u32)>) {
        let mut mine = self.tree.children(to).to_vec();
        mine.sort_unstable();
        mine.retain(|m| !ids.iter().any(|i| i.1 == *m));
        let mut theirs = old.tree.children(from).to_vec();
        theirs.sort_unstable();
        for a in theirs.iter().filter_map(|id| old.get(*id)) {
            let known = a.model.is_empty() || self.models.contains_key(&a.model);
            if a.char.is_some() || !known || ids.iter().any(|i| i.0 == a.id) {
                continue;
            }
            let same = mine.iter().position(|m| self.get(*m).is_some_and(|b| b.name == a.name && b.model == a.model));
            let took = || self.took(&a.name, &a.model, to).filter(|t| !ids.iter().any(|i| i.1 == *t));
            let here = same.map(|k| mine.swap_remove(k)).or_else(took);
            let id = here.unwrap_or_else(|| self.add(&a.name, &a.model));
            let b = self.get_mut(id).unwrap();
            b.dress(a);
            b.place(a, shift);
            if here.is_none() {
                self.unpack(old, a, id, shift);
            }
            ids.push((a.id, id));
            self.hand_over(old, (a.id, id), shift, ids);
        }
        mine.into_iter().for_each(|id| self.remove(id));
    }
    /// Einem Ding, das es hier noch nicht gab und schon an seinem Platz steht, alles Weitere geben
    fn unpack(&mut self, old: &World, a: &Entity, id: u32, shift: Vec3) {
        if let Some(p) = &a.sprite
            && let Err(e) = self.set_sprite(id, &p.desc)
        {
            log::warn!("carry: '{}' comes along without its picture, {e:#}", a.name);
        }
        let b = self.get_mut(id).unwrap();
        (b.tags, b.saved, b.effect) = (a.tags.clone(), a.saved.clone(), a.effect.clone());
        (b.climb, b.breaks, b.falls, b.ladder) = (a.climb, a.breaks, a.falls, a.ladder.clone());
        b.body = a.body.as_ref().map(|b| Body { on: false, ..b.clone() });
        if let Some(b) = &a.body
            && let Err(e) = self.collider(id, b.on)
        {
            log::warn!("carry: '{}' comes along without its collider, {e:#}", a.name);
        }
        if let Some(mut s) = old.own_effect(a.id).cloned() {
            (s.id, s.follow) = (self.new_id(), Some(id));
            s.shift(shift);
            self.fx.sources.push(s);
        }
    }
    /// Dieselben Träger und Reittiere wie vorher, unter ihren neuen Nummern. Was nicht mitkam, trägt niemanden mehr
    fn tie(&mut self, old: &World, ids: &[(u32, u32)]) {
        let new = |id: u32| ids.iter().find(|i| i.0 == id).map(|i| i.1);
        for &(from, to) in ids {
            let link = old.tree.link(from);
            if let Some(up) = link.parent.and_then(new)
                && let Some(place) = self.get(to).map(Entity::world_place)
            {
                if let Err(e) = self.hang_below(to, Some(up), link.local, link.socket) {
                    log::warn!("carry: something comes along without its parent, {e:#}");
                }
                self.entities.put(to, place);
            }
            if !link.active {
                let _ = self.activate(to, false);
            }
            let Some(e) = self.get_mut(to) else { continue };
            if let Some(c) = &mut e.char
                && let Some(m) = c.mount
            {
                c.mount = new(m.on).map(|on| Mount { on, ..m });
                if c.mount.is_none() {
                    (c.anim.saddle, c.grounded) = (None, false);
                }
            }
        }
    }
}
impl Entity {
    /// In 2D: Bild und Schwung. Die Ebene bestimmt die neue Szene
    fn go_on(&mut self, a: &mut Entity) {
        if let (Some(s), Some(o)) = (&mut self.sprite, &mut a.sprite) {
            (o.layer, o.desc.order) = (s.layer, s.desc.order);
            std::mem::swap(&mut o.desc.layer, &mut s.desc.layer);
            std::mem::swap(o, s);
        }
        let old = a.body2.as_ref().and_then(|b| b.mover.as_ref());
        if let (Some(m), Some(o)) = (self.body2.as_mut().and_then(|b| b.mover.as_mut()), old) {
            (m.vel, m.ground, m.drop) = (o.vel, o.ground, o.drop);
        }
    }
    /// Aussehen eines anderen Dings übernehmen
    fn dress(&mut self, a: &Entity) {
        (self.wet, self.soak, self.dirt, self.dirt_color) = (a.wet, a.soak, a.dirt, a.dirt_color);
        (self.snow, self.glow, self.tint, self.variation) = (a.snow, a.glow, a.tint, a.variation);
        (self.dissolve, self.visible, self.wind, self.far) = (a.dissolve, a.visible, a.wind, a.far);
        (self.rt, self.rt_detail) = (a.rt, a.rt_detail);
        (self.light, self.fire, self.paint) = (a.light.clone(), a.fire.clone(), a.paint.clone());
        // Wischer meldet das neue Skript selbst wieder an
        self.decals = Arc::new(a.decals.iter().filter(|d| d.wipe.is_none()).cloned().collect());
        (self.channels, self.mark, self.shade, self.unseen) = (a.channels, a.mark, a.shade.clone(), a.unseen);
    }
    fn place(&mut self, a: &Entity, shift: Vec3) {
        (self.pos, self.rot, self.scale) = (a.pos + shift, a.rot, a.scale);
        (self.prev, self.shown) = (glam::Mat4::from_translation(shift) * a.prev, a.shown);
        // Auf diese Stelle der Welt zeigt seine Lampe
        self.light.iter_mut().filter_map(|l| l.target.as_mut()).for_each(|t| *t += shift);
    }
}

#[cfg(test)]
mod tests {
    use crate::anim::shift_bone;
    use glam::{Quat, Vec3};
    #[test]
    fn dual_quaternion_moves_with_the_world() {
        let (q, t, by) = (Quat::from_rotation_y(0.7), Vec3::new(3.0, -1.0, 2.0), Vec3::new(-40.25, 7.5, 12.0));
        let bone = |t: Vec3| {
            let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
            [q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [1.0, 0.0, 0.0, 0.0]]
        };
        let mut a = bone(t);
        shift_bone(&mut a, by);
        let b: [[f32; 4]; 3] = bone(t + by);
        assert!(a.iter().flatten().zip(b.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-4), "{a:?} {b:?}");
    }
}
