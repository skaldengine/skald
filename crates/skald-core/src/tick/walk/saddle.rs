//! Reiter: Sie laufen nicht selbst, sondern sitzen nach allen anderen auf, wenn ihr Tier schon seine Haltung hat.
use crate::{
    anim::{Input, Ride},
    world::{Event, Mount, World},
};
use glam::{Quat, Vec3};

impl World {
    /// Aufsteigen. `seconds`: so lange dauert es, 0 = sitzt sofort.
    pub fn mount(&mut self, who: u32, on: u32, seconds: f32) -> anyhow::Result<()> {
        use anyhow::{Context, ensure};
        let beast = self.get(on).context("the animal no longer exists")?;
        let plan = beast.char.as_ref().and_then(|c| c.anim.rig.beast.clone());
        ensure!(
            plan.is_some_and(|p| p.seat.is_some()),
            "'{}' has no saddle. Add [beast.seat] to its character file.",
            beast.name
        );
        ensure!(self.rider(on).is_none_or(|r| r == who), "somebody already sits on '{}'", beast.name);
        let (at, yaw) = (beast.pos, beast.char.as_ref().unwrap().yaw);
        let e = self.get_mut(who).context("the character no longer exists")?;
        let (pos, name) = (e.pos, e.name.clone());
        let c = e.char.as_mut().with_context(|| format!("'{name}' is not a character"))?;
        ensure!(c.anim.rig.beast.is_none() && c.anim.rig.free.is_none(), "'{name}' has no human body and cannot ride");
        let from = Quat::from_rotation_y(-yaw.to_radians()) * (pos - at);
        let rate = if seconds > 0.0 { 1.0 / seconds } else { 1e6 };
        let side = if from.x > 0.0 { 1.0 } else { -1.0 };
        c.mount = Some(Mount { on, k: 0.0, rate, side, from, turn: c.yaw - yaw, place: None });
        c.attack = None;
        Ok(())
    }
    /// Absteigen, auf der Seite `side` (−1 links, 1 rechts)
    pub fn dismount(&mut self, who: u32, seconds: f32, side: f32) {
        let Some(m) = self.get(who).and_then(|e| e.char.as_ref()).and_then(|c| c.mount) else { return };
        let Some((pos, yaw, scale)) =
            self.get(m.on).and_then(|e| e.char.as_ref().map(|c| (e.pos, c.yaw, e.scale.x * c.desc.radius)))
        else {
            return;
        };
        let off = Vec3::new(side.signum() * (scale + 0.42), 0.0, 0.0);
        let at = pos + Quat::from_rotation_y(yaw.to_radians()) * off;
        let floor = self.deck(at + Vec3::Y * 0.5).map_or(f32::MIN, |d| d.y).max(self.ground(at.x, at.z));
        if let Some(c) = self.get_mut(who).and_then(|e| e.char.as_mut())
            && let Some(m) = &mut c.mount
        {
            m.rate = if seconds > 0.0 { -1.0 / seconds } else { -1e6 };
            (m.side, m.from, m.turn, m.place) = (side.signum(), off, 0.0, Some(at.with_y(floor)));
        }
    }
    /// Wer sitzt auf diesem Tier?
    pub fn rider(&self, on: u32) -> Option<u32> {
        self.entities
            .iter()
            .find(|e| e.char.as_ref().is_some_and(|c| c.mount.is_some_and(|m| m.on == on)))
            .map(|e| e.id)
    }
    /// Alle Reiter an ihren Platz. `chars`: Stellen aller Figuren
    pub(super) fn seat_riders(&mut self, chars: &[usize], wind: Vec3) {
        for &i in chars {
            let Some(m) = self.entities[i].char.as_ref().unwrap().mount else { continue };
            let (look, dt) = (self.look_at(i), self.dt);
            let seat = self.get(m.on).and_then(|h| {
                let c = h.char.as_ref()?;
                let (bone, d) = c.anim.rig.beast.as_ref()?.seat.as_ref()?;
                let ((q, p), s) = (c.anim.global[*bone], h.scale.x);
                Some((q, p + q * (d.at * s), d.stirrup.map(|x| x * s), h.pos, c.yaw, c.vel, c.anim.beast.rhythm()))
            });
            self.clip_time(i, dt);
            let e = &mut self.entities[i];
            let (id, scale) = (e.id, e.scale.x);
            let c = e.char.as_mut().unwrap();
            let Some((q, at, stirrup, pos, yaw, vel, (trot, gallop, phase))) = seat else {
                // Das Tier ist weg
                (c.mount, c.anim.saddle, c.grounded) = (None, None, false);
                continue;
            };
            let first = c.anim.saddle.is_none();
            let k = (m.k + m.rate * dt).clamp(0.0, 1.0);
            let turned = Quat::from_rotation_y(yaw.to_radians());
            let ground = m.place.unwrap_or(pos + turned * m.from);
            if m.rate < 0.0 && k <= 0.0 {
                (c.mount, c.anim.saddle, c.yaw, c.vel, c.want) = (None, None, yaw + m.turn, Vec3::ZERO, Vec3::ZERO);
                (c.grounded, c.vy, c.stance.last, c.stance.ease) = (true, 0.0, ground, 0.0);
                (e.pos, e.rot) = (ground, Quat::from_rotation_y(c.yaw.to_radians()));
                self.events.push(Event::Done { entity: id, clip: "dismount".into() });
                continue;
            }
            if m.k < 1.0 && k >= 1.0 {
                self.events.push(Event::Done { entity: id, clip: "mount".into() });
            }
            let root = at - Vec3::Y * stirrup[1];
            c.mount = Some(Mount { k, ..m });
            let stand = (turned.inverse() * (ground - at), m.turn);
            c.anim.saddle = Some(Ride { q, at, stirrup, k, side: m.side, stand, trot, gallop, phase });
            (c.yaw, c.vel, c.want, c.vy, c.grounded) = (yaw, vel, Vec3::ZERO, 0.0, true);
            (c.stance.on, c.stance.last, c.stance.ease, c.stance.sliding) = (0, root, 0.0, false);
            (e.pos, e.rot) = (root, Quat::from_rotation_y(yaw.to_radians()));
            if first && k >= 1.0 {
                c.anim.reset();
            }
            let input = Input {
                pos: root,
                yaw,
                scale,
                vel,
                look,
                wind,
                airborne: false,
                second: c.desc.weapon.as_ref().map_or(0.115, |w| w.second),
                ..Default::default()
            };
            if dt > 0.0 || c.anim.is_fresh() {
                c.anim.solve(&input, dt, &|_, _| (root.y, Vec3::Y), None);
            }
            c.anim.falls.clear();
            let (palms, hold) = (c.anim.weapon.map(|m| m.w_axis.truncate()), ((k - 0.8) * 5.0).clamp(0.0, 1.0));
            if let Some(h) = self.get_mut(m.on) {
                let s = h.scale.x;
                h.char.iter_mut().for_each(|c| c.anim.take_reins(palms, hold, s));
            }
        }
    }
}
