use super::Garage;
use crate::world::{Event, FallDesc, World};
use glam::Vec3;

const UP: (f32, f32) = (0.12, 2.4);
const LIES: f32 = 1.2;

impl Garage {
    pub(super) fn spills(&mut self, w: &mut World) {
        for (id, v) in &mut self.cars {
            let down = v.car.s.down;
            if v.lies == down {
                continue;
            }
            v.lies = down;
            if !down || v.led {
                continue;
            }
            let (_, _, was, _) = v.sent;
            let speed = was.length();
            let throws = v.make.desc.lean.is_some_and(|l| l.throws > 0.0);
            let who = if throws { w.rider(*id) } else { None };
            let pos = v.car.s.pos.as_vec3();
            w.events.push(Event::Note {
                kind: "thrown",
                who: *id,
                by: who.unwrap_or(0),
                pos,
                name: String::new(),
                value: speed,
            });
            let Some(who) = who.filter(|_| !w.others.follows()) else { continue };
            if let Some(c) = w.get_mut(who).and_then(|e| e.char.as_mut()) {
                (c.mount, c.anim.saddle, c.grounded) = (None, None, false);
            }
            let up = Vec3::Y * (speed * UP.0).min(UP.1);
            let d = FallDesc { vel: Some(up), rise: Some(LIES), ..Default::default() };
            w.fall(who, &d).ok();
        }
    }
}
