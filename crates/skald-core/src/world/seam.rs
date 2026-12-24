//! Naht zwischen zwei Szenen: Figuren, Teilchen und Kamera wandern ohne Schnitt in die nächste Welt hinüber.
use super::{AudioCmd, Entity, World};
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
        let mut ids = vec![];
        for n in &s.carry {
            let from = old.find(n).with_context(|| format!("carry: there is nothing called '{n}' in this scene"))?;
            let to = self
                .find(n)
                .with_context(|| format!("carry: scenes/{}.toml has no entity called '{n}'", self.scene_name))?;
            self.inherit(old, from, to, s.shift)?;
            self.fires.inherit(&mut old.fires, from, to);
            ids.push((from, to));
            self.hand_over(old, from, to, s.shift);
        }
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
        self.lead = old.clock();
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
    fn inherit(&mut self, old: &mut World, from: u32, to: u32, shift: Vec3) -> Result<()> {
        let (Some(a), Some(b)) = (old.get_mut(from), self.get_mut(to)) else { return Ok(()) };
        let kind = |e: &Entity| e.char.as_ref().map(|c| c.name.clone());
        ensure!(
            kind(a) == kind(b),
            "carry: '{}' is a different character in the next scene ({:?} and {:?})",
            a.name,
            kind(a),
            kind(b)
        );
        std::mem::swap(&mut b.char, &mut a.char);
        if let Some(c) = &mut b.char {
            c.shift(shift);
        }
        b.model = std::mem::take(&mut a.model);
        b.go_on(a);
        b.dress(a);
        b.place(a, shift);
        Ok(())
    }
    /// Was am Ding hängt: Gleichnamiges übernehmen, Zusätzliches mitbringen, Abgelegtes weglassen
    fn hand_over(&mut self, old: &mut World, from: u32, to: u32, shift: Vec3) {
        let hangs = |e: &Entity, id: u32| e.attach.as_ref().is_some_and(|a| a.parent == id);
        let mut mine: Vec<u32> = self.entities.iter().filter(|e| hangs(e, to)).map(|e| e.id).collect();
        let had: Vec<u32> = old.entities.iter().filter(|e| hangs(e, from)).map(|e| e.id).collect();
        for was in had {
            let a = old.get(was).unwrap();
            if a.char.is_some() || !self.models.contains_key(&a.model) && !a.model.is_empty() {
                continue;
            }
            let same = mine.iter().position(|m| self.get(*m).is_some_and(|b| b.name == a.name && b.model == a.model));
            let id = match same {
                Some(k) => mine.swap_remove(k),
                None => {
                    let id = self.add(&a.name, &a.model);
                    if let Some(p) = &a.sprite
                        && let Err(e) = self.set_sprite(id, &p.desc)
                    {
                        log::warn!("carry: '{}' comes along without its picture, {e:#}", a.name);
                    }
                    id
                }
            };
            let b = self.get_mut(id).unwrap();
            b.dress(a);
            b.place(a, shift);
            b.attach = a.attach.clone();
            b.attach.as_mut().unwrap().parent = to;
            self.fires.inherit(&mut old.fires, was, id);
        }
        mine.into_iter().for_each(|id| self.remove(id));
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
        (self.dissolve, self.visible, self.wind, self.rt, self.far) = (a.dissolve, a.visible, a.wind, a.rt, a.far);
        (self.light, self.fire, self.paint) = (a.light.clone(), a.fire, a.paint.clone());
        // Wischer meldet das neue Skript selbst wieder an
        self.decals = Arc::new(a.decals.iter().filter(|d| d.wipe.is_none()).cloned().collect());
        (self.channels, self.mark, self.shade) = (a.channels, a.mark, a.shade.clone());
    }
    fn place(&mut self, a: &Entity, shift: Vec3) {
        (self.pos, self.rot, self.scale) = (a.pos + shift, a.rot, a.scale);
        self.prev = glam::Mat4::from_translation(shift) * a.prev;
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
