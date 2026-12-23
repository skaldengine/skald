//! Haltungen, die sich ferne Figuren teilen. Laufen zwei von derselben Sorte an derselben Stelle derselben Aufnahme, sehen
//! sie aus der Ferne gleich aus: Eine wird gerechnet, die andere zieht deren Haltung an. Was sie sonst weiß (Zustand,
//! Zeit, Weg, Schritte), führt jede für sich weiter.
use super::{
    super::{
        animator::{Animator, Footfall, Ground, Input},
        far::Stand,
        rig::Rig,
    },
    Motion,
};
use glam::{Mat4, Quat, Vec3};
use skald_asset::motion::{Human as H, Take};
use std::{collections::HashMap, sync::Arc};

/// So lange gilt eine Haltung, Sekunden. Danach haben Wind und Stoff sich geändert
const LIFE: f32 = 2.0;
/// So viele Haltungen werden höchstens aufgehoben
const ROOM: usize = 1024;
/// Zeiten einer Aufnahme, die als gleich gelten: Schritte je Sekunde
const STEPS: f32 = 30.0;

/// Woran man gleiche Haltungen erkennt. Skelett und Aufnahme zählen als Adresse: `Shared` hält beide am Leben, damit
/// keine zweimal vergeben wird
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    rig: usize,
    take: usize,
    mirror: bool,
    /// Stelle in der Aufnahme
    at: i32,
    /// Geschwindigkeit aus Sicht der Figur, in halben m/s
    way: [i32; 2],
}
/// Eine Haltung, von der Figur aus gesehen
#[derive(Debug)]
pub struct Shared {
    bones: Vec<(Quat, Vec3)>,
    held: [Mat4; 2],
    scale: f32,
    /// Stoff und Haare waren schon in Bewegung
    settled: bool,
    _alive: Option<(Arc<Rig>, Arc<Take>)>,
}
/// Neu gerechnet, für alle nach ihr
pub type Gift = (Key, Arc<Shared>);

/// Alle geteilten Haltungen einer Welt, und wann sie dazukamen
#[derive(Default)]
pub struct Crowd {
    poses: HashMap<Key, (Arc<Shared>, f32)>,
    now: f32,
}
fn lives(born: f32, now: f32) -> bool {
    (0.0..LIFE).contains(&(now - born))
}
impl Crowd {
    /// Was in diesem Bild dazukam. Von zwei gleichen gilt die erste, es sei denn, nur bei der zweiten fällt der Stoff schon
    pub fn add(&mut self, new: impl Iterator<Item = Gift>, now: f32) {
        self.now = now;
        if self.poses.len() > ROOM {
            self.poses.retain(|_, p| lives(p.1, now));
        }
        for (k, p) in new {
            let old = self.poses.get(&k).filter(|o| lives(o.1, now) && (o.0.settled || !p.settled));
            if old.is_none() && self.poses.len() <= ROOM {
                self.poses.insert(k, (p, now));
            }
        }
    }
    fn find(&self, k: &Key) -> Option<Arc<Shared>> {
        self.poses.get(k).filter(|p| lives(p.1, self.now)).map(|p| p.0.clone())
    }
}

impl Animator {
    /// Bei dieser Haltung darf die Figur auf andere schauen. Nur nach `due`
    pub fn join(&mut self, c: &Arc<Crowd>) {
        if self.mixes()
            && let Some(f) = &mut self.far
        {
            f.crowd = Some(c.clone());
        }
    }
    /// Die Haltung, die andere von ihr übernehmen können
    pub fn gift(&mut self) -> Option<Gift> {
        self.far.as_mut()?.gift.take()
    }
    /// Woran man ihre Haltung erkennt, wenn sie allein aus einer Aufnahme kommt und sie auf ebenem Boden ist
    pub(super) fn alike(&self, m: &Motion, i: &Input, u: f32, ground: Ground) -> Option<Key> {
        self.far.as_ref()?.crowd.as_ref()?;
        let b = m.base.as_ref().filter(|b| !b.resting() && b.alone())?;
        let bare = self.layers.is_empty() && m.overlays.is_empty() && !i.airborne && i.hold.is_none();
        let calm = self.hurt.length_squared() < 1e-4 && self.aims.length_squared() < 1.0 && i.afloat <= 0.0;
        if !bare || !calm || !self.life.calm() || ground(i.pos.x, i.pos.z).1.y < 0.985 {
            return None;
        }
        let p = b.playing()?;
        let way = Quat::from_rotation_y(-i.yaw.to_radians()) * i.vel / u.max(1e-3);
        Some(Key {
            rig: Arc::as_ptr(&self.rig) as usize,
            take: Arc::as_ptr(&p.clip.take) as usize,
            mirror: p.clip.mirror.is_some(),
            at: ((p.clip.from + p.to) * STEPS).round() as i32,
            way: [way.x, way.z].map(|v| (v * 2.0).round() as i32),
        })
    }
    /// Zieht die Haltung einer anderen an, wenn es sie gibt. Die eigene Bewegung ist schon ein Bild weiter
    pub(super) fn mimic(&mut self, k: &Key, m: &mut Motion, i: &Input, u: f32) -> bool {
        let Some(f) = &mut self.far else { return false };
        let Some(p) = f.crowd.as_ref().and_then(|c| c.find(k)).filter(|p| p.bones.len() == self.global.len()) else {
            return false;
        };
        let s = Stand { pos: i.pos + m.drift.pos, yaw: i.yaw + m.drift.yaw.to_degrees(), scale: i.scale };
        let (q, size) = (s.turn(), s.scale / p.scale.max(1e-3));
        for (g, b) in self.global.iter_mut().zip(&p.bones) {
            *g = ((q * b.0).normalize(), s.pos + q * (b.1 * size));
        }
        for k in 0..2 {
            let (r, at) = self.global[self.rig.arm[k].c];
            let mut held = p.held[k];
            held.w_axis = (held.w_axis.truncate() * size).extend(1.0);
            self.weapon[k] = Mat4::from_rotation_translation(r, at) * held;
        }
        // Ihre Schritte sind trotzdem zu hören
        let soles = m.base.as_ref().and_then(|b| b.feet());
        let down = soles.map_or([false; 2], |s| s.map(|s| s.down));
        let was = if std::mem::replace(&mut f.alike, true) { f.down } else { down };
        f.down = down;
        let force = 0.55 + 0.1 * (i.vel.length() / u.max(1e-3)).min(7.0);
        for k in (0..2).filter(|k| down[*k] && !was[*k]) {
            if let Some(b) = m.map.bone[H::TOE[k]].or(m.map.bone[H::FOOT[k]]) {
                self.falls.push(Footfall { pos: self.global[b].1, yaw: s.yaw, right: k == 1, force, on: i.on });
            }
        }
        m.take_cut();
        (m.stood, m.slide) = ([None; 2], 0.0);
        self.air = false;
        true
    }
    /// Trug sie bis eben die Haltung einer anderen? Dann setzen Füße und Stoff neu an
    pub(super) fn return_to_self(&mut self) {
        if self.far.as_mut().is_some_and(|f| std::mem::take(&mut f.alike)) {
            self.fresh = true;
        }
    }
    /// Die eigene Haltung für andere hinterlegen. `settled`: Sie hat schon länger selbst gerechnet
    pub(super) fn give(&mut self, k: Key, m: &Motion, i: &Input, settled: bool) {
        let Some(p) = m.base.as_ref().and_then(|b| b.playing()).filter(|_| m.inertia.left() <= 0.0) else { return };
        let back = Quat::from_rotation_y(-i.yaw.to_radians());
        let held = [0, 1].map(|k| {
            let (r, at) = self.global[self.rig.arm[k].c];
            Mat4::from_rotation_translation(r, at).inverse() * self.weapon[k]
        });
        let shared = Shared {
            bones: self.global.iter().map(|g| (back * g.0, back * (g.1 - i.pos))).collect(),
            held,
            scale: i.scale,
            settled,
            _alive: Some((self.rig.clone(), p.clip.take.clone())),
        };
        if let Some(f) = &mut self.far {
            f.gift = Some((k, Arc::new(shared)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pose(settled: bool, x: f32) -> Arc<Shared> {
        let bones = vec![(Quat::IDENTITY, Vec3::X * x)];
        Arc::new(Shared { bones, held: [Mat4::IDENTITY; 2], scale: 1.0, settled, _alive: None })
    }
    #[test]
    fn a_pose_is_shared_for_a_while_and_a_settled_one_wins() {
        let key = |at| Key { rig: 1, take: 2, mirror: false, at, way: [0, -3] };
        let mut c = Crowd::default();
        let x = |c: &Crowd, at| c.find(&key(at)).map(|p| p.bones[0].1.x);
        c.add([(key(3), pose(false, 1.0)), (key(3), pose(false, 2.0))].into_iter(), 5.0);
        assert_eq!((x(&c, 3), x(&c, 4)), (Some(1.0), None), "the first one counts");
        c.add([(key(3), pose(true, 3.0))].into_iter(), 5.5);
        c.add([(key(3), pose(true, 4.0))].into_iter(), 6.0);
        assert_eq!(x(&c, 3), Some(3.0));
        c.add(std::iter::empty(), 7.6);
        assert_eq!(x(&c, 3), None, "too old");
        c.add([(key(3), pose(false, 5.0))].into_iter(), 7.6);
        assert_eq!(x(&c, 3), Some(5.0));
        c.add(std::iter::empty(), 1.0);
        assert_eq!(x(&c, 3), None, "the clock was set back");
    }
}
