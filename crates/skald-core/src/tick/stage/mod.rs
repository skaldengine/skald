//! Eine Zwischenszene in der Welt des Editors: Figuren, Dinge und Lampen stehen für die Dauer eines Bildes so da, wie
//! ihre Spuren es sagen. Danach steht alles wieder wie in der Szene, damit niemand das Falsche bearbeitet.
mod part;

pub use part::{Act, Hang, Staged, Steps};

use crate::{
    anim::Clip,
    scene::quat_deg,
    world::{Look, World},
};
use glam::Vec3;
use part::{Was, dress};
use std::{collections::HashMap, sync::Arc};

/// Name der Ebene, auf der Gesten liegen, wie in `lua/cutscene/actor.luau`
const HANDS: &str = "cutscene";

/// Was eine Figur gerade spielt
#[derive(Default)]
struct Cues {
    clip: Option<(String, f32)>,
    gesture: Option<(String, f32)>,
    mood: Option<(String, f32)>,
    /// Ihre eigene Grundhaltung
    base: Option<Arc<Clip>>,
}
#[derive(Default)]
pub struct Stage {
    was: Vec<Was>,
    cues: HashMap<u32, Cues>,
}
impl Stage {
    /// Vor dem Bild: alles an seinen Platz. `fresh`: Die Zeit ist gesprungen, Aufnahmen beginnen dort ohne Übergang.
    /// Mehrere Schritte lassen Gang und Überblendungen einschwingen
    pub fn set(&mut self, w: &mut World, fresh: bool, steps: &[(f32, Vec<Staged>)]) {
        // Scheiterte das letzte Bild, steht noch alles auf der Bühne
        self.strike(w);
        let all = steps.last().map_or(&[][..], |s| &s.1[..]);
        let gone: Vec<u32> = self.cues.keys().filter(|id| all.iter().all(|s| s.id != **id)).copied().collect();
        gone.into_iter().for_each(|id| self.release(w, id));
        self.was = all.iter().filter_map(|s| w.get(s.id)).map(|e| Was::of(e, w.tree.link(e.id))).collect();
        let mut chars: Vec<usize> = all.iter().filter_map(|s| w.index(s.id)).collect();
        chars.retain(|i| w.entities[*i].char.is_some());
        chars.sort_unstable();
        chars.dedup();
        let (dt, wind) = (w.dt, w.wind());
        for (n, (secs, now)) in steps.iter().enumerate() {
            for s in now {
                self.put(w, s, fresh && n == 0);
            }
            if *secs > 0.0 && !chars.is_empty() {
                w.dt = *secs;
                w.move_chars(&chars, wind);
                // Den Weg geben die Spuren vor, nicht die Füße
                for s in now {
                    let p = stand(w, s);
                    w.get_mut(s.id).into_iter().for_each(|e| e.pos = p.unwrap_or(e.pos));
                }
            }
            w.carry();
        }
        w.dt = dt;
        for s in all {
            // Sonst hielte `breathe` sie für versetzt und stellte sie neu auf
            w.get_mut(s.id).into_iter().for_each(|e| e.prev = e.xform());
        }
    }
    /// Nach dem Bild: alles wie in der Szene
    pub fn strike(&mut self, w: &mut World) {
        if self.was.is_empty() {
            return;
        }
        for was in self.was.drain(..) {
            was.rehang(w);
            if let Some(e) = w.get_mut(was.id) {
                was.back(e);
            }
        }
        w.settle();
    }
    fn release(&mut self, w: &mut World, id: u32) {
        let old = self.cues.remove(&id).unwrap_or_default();
        let Some(c) = w.get_mut(id).and_then(|e| e.char.as_mut()) else { return };
        if old.gesture.is_some() {
            c.anim.motion().lift(HANDS, 0.0);
        }
        if let Some(f) = c.face.as_mut().filter(|_| old.mood.is_some()) {
            f.relax(0.0);
        }
        old.base.into_iter().for_each(|b| c.anim.set_base(b));
        c.anim.show(None);
    }
    fn put(&mut self, w: &mut World, s: &Staged, fresh: bool) {
        let at = stand(w, s);
        if let Some(h) = &s.hang {
            let bone = Some(&h.bone[..]).filter(|b| !b.is_empty());
            if let Err(e) = w.hang_on(s.id, h.on, bone, h.at, h.tilt) {
                log::debug!("{e:#}");
            }
        }
        let Some(e) = w.get_mut(s.id) else { return };
        e.pos = at.unwrap_or(e.pos);
        e.scale = s.size.map_or(e.scale, Vec3::splat);
        e.visible = s.visible.unwrap_or(e.visible);
        for (n, v) in &s.values {
            dress(e, n, v);
        }
        match (&mut e.char, s.yaw) {
            (Some(c), yaw) => {
                c.yaw = yaw.unwrap_or(c.yaw);
                (c.want, c.vel, c.vy, c.grounded) = (s.vel, s.vel, 0.0, true);
                c.look = match s.look {
                    Some(Ok(id)) => Look::Entity(id),
                    Some(Err(p)) => Look::At(p),
                    None => Look::None,
                };
                self.perform(w, s, fresh);
            }
            (None, Some(yaw)) => e.rot = quat_deg([yaw, 0.0, 0.0]),
            _ => {}
        }
        if let (Some(r), Some(e)) = (s.rot, w.get_mut(s.id)) {
            e.rot = quat_deg(r);
        }
    }
    /// Aufnahmen, Gesten und Gesicht: nur anfassen, wenn etwas Neues beginnt
    fn perform(&mut self, w: &mut World, s: &Staged, fresh: bool) {
        let find = |n: &str| w.clip(s.id, n).inspect_err(|e| log::debug!("{e:#}")).ok();
        let clip = s.clip.as_ref().and_then(|a| Some((a, find(&a.name)?)));
        let gesture = s.gesture.as_ref().and_then(|a| Some((a, find(&a.name)?)));
        let base = s.base.as_ref().and_then(|n| find(n));
        let Some(c) = w.get_mut(s.id).and_then(|e| e.char.as_mut()) else { return };
        let q = self.cues.entry(s.id).or_default();
        // Eine neue Welt oder ein Sprung: Was vorher lief, zählt nicht
        let fresh = fresh || c.anim.is_fresh();
        if fresh {
            (q.clip, q.gesture) = (None, None);
            c.anim.show(None);
        }
        let name = |a: &Option<(&Act, Arc<Clip>)>| a.as_ref().map(|(a, _)| (a.name.clone(), a.since));
        if let Some(b) = base.filter(|b| b.name != c.anim.base.name) {
            q.base.get_or_insert_with(|| c.anim.base.clone());
            c.anim.set_base(b);
        } else if s.base.is_none()
            && let Some(old) = q.base.take()
        {
            c.anim.set_base(old);
        }
        let new = name(&clip);
        if new != q.clip {
            match &clip {
                // Im Lauf beginnt sie von vorn, nach einem Sprung mittendrin
                Some((a, k)) => {
                    let t = if k.looped { a.t % k.len.max(0.01) } else { a.t.min(k.len) };
                    if k.looped || a.hold || a.t < k.len {
                        c.anim.play(k.clone(), if fresh { 0.0 } else { a.fade }, a.speed, t, a.hold);
                    }
                }
                None => c.anim.stop(0.3),
            }
            q.clip = new;
        }
        let new = name(&gesture);
        if new != q.gesture && c.anim.rig.human() {
            let m = c.anim.motion();
            match &gesture {
                Some((a, k)) if k.looped || a.t < k.len => {
                    if let Err(e) = m.overlay(HANDS, k.clone(), a.fade, a.speed, 1.0) {
                        log::debug!("{e:#}");
                    }
                }
                _ => m.lift(HANDS, 0.3),
            }
            q.gesture = new;
        }
        if let Some(f) = c.face.as_mut().filter(|_| s.mood != q.mood) {
            f.relax(0.3);
            if let Some(Err(e)) = s.mood.as_ref().map(|(n, k)| f.express(n, *k, 0.3)) {
                log::debug!("{e:#}");
            }
            q.mood.clone_from(&s.mood);
        }
    }
}
/// Wo ein Ding steht. Figuren gehen auf dem Boden, wenn einer in der Nähe ihres Wegs liegt
fn stand(w: &World, s: &Staged) -> Option<Vec3> {
    let p = s.pos?;
    if w.get(s.id)?.char.is_none() {
        return Some(p);
    }
    let y = w.below(p.x, p.z, p.y + 0.5).y;
    Some(if (y - p.y).abs() < 1.0 { p.with_y(y) } else { p })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    use serde_json::json;
    fn at(id: u32, x: f32) -> Staged {
        let values = vec![("snow".into(), json!(0.5)), ("power".into(), json!(40))];
        Staged { id, pos: Some(Vec3::X * x), size: Some(2.0), visible: Some(false), values, ..Default::default() }
    }
    #[test]
    fn everything_is_back_after_the_picture() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let id = w.add("lamp", "");
        let (light, snow) = (w.get(id).unwrap().light.is_some(), w.get(id).unwrap().snow);
        let mut s = Stage::default();
        s.set(&mut w, true, &[(0.0, vec![at(id, 3.0)])]);
        let e = w.get(id).unwrap();
        assert_eq!((e.pos.x, e.scale.x, e.visible, e.snow), (3.0, 2.0, false, 0.5));
        assert_eq!(e.light.as_ref().and_then(|l| l.power), Some(40.0));
        // Ein zweites Bild, ohne dass das erste abgeräumt wurde, merkt sich trotzdem den alten Platz
        s.set(&mut w, false, &[(0.0, vec![at(id, 5.0)])]);
        s.strike(&mut w);
        let e = w.get(id).unwrap();
        assert_eq!((e.pos.x, e.scale.x, e.visible, e.snow), (0.0, 1.0, true, snow));
        assert_eq!(e.light.is_some(), light);
    }
    #[test]
    fn a_thing_hangs_on_another_while_it_is_shown() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let (cart, box_) = (w.add("cart", ""), w.add("box", ""));
        let hang = Some(Hang { on: cart, bone: String::new(), at: Vec3::Y, tilt: Vec3::ZERO });
        let now = vec![at(cart, 4.0), Staged { id: box_, hang, ..Default::default() }];
        let mut s = Stage::default();
        s.set(&mut w, true, &[(0.0, now)]);
        assert!(w.get(box_).unwrap().pos.distance(Vec3::new(4.0, 2.0, 0.0)) < 1e-3, "{}", w.get(box_).unwrap().pos);
        s.strike(&mut w);
        assert!(!w.get(box_).unwrap().is_child() && w.get(box_).unwrap().pos == Vec3::ZERO);
    }
}
