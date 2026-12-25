use super::bodies::{Body2, Part, press, stride};
use crate::world::{Entity, World};
use glam::Vec2;

const QUIET: f32 = 0.6;
const FAR: f32 = 3.0;

#[derive(Clone)]
pub struct Ahead {
    guess: bool,
    idle: f32,
    slip: Vec2,
}
impl Body2 {
    pub(super) fn steps_ahead(&mut self, dt: f32) -> bool {
        let Some(a) = &mut self.ahead else { return false };
        a.idle += dt;
        if a.idle > QUIET && !a.guess {
            self.ahead = None;
        }
        self.ahead.is_some()
    }
    pub(crate) fn ease(&mut self, ease: f32) {
        if let Some(a) = &mut self.ahead {
            a.slip *= ease;
            if a.slip.length_squared() < 1e-7 {
                a.slip = Vec2::ZERO;
            }
        }
    }
    pub(crate) fn glide(&mut self, by: Vec2) {
        if let Some(a) = &mut self.ahead {
            a.slip = if by.length() < FAR { by } else { Vec2::ZERO };
        }
    }
}
impl Entity {
    pub(crate) fn slip2(&self) -> Vec2 {
        self.body2.as_ref().and_then(|b| b.ahead.as_ref()).map_or(Vec2::ZERO, |a| a.slip)
    }
}
impl World {
    pub(crate) fn ahead2(&mut self, id: u32, guess: bool) {
        let body = self.get_mut(id).and_then(|e| e.body2.as_mut());
        let Some(b) = body.filter(|b| b.mover.is_some()) else { return };
        b.led = false;
        if b.ahead.as_ref().is_none_or(|a| a.guess != guess) {
            b.ahead = Some(Ahead { guess, idle: 0.0, slip: Vec2::ZERO });
        }
    }
    pub(crate) fn drive2(&mut self, id: u32, dt: f32) {
        let Self { flat, entities, events, .. } = self;
        let (Some(p), Some(i)) = (flat.as_mut(), entities.at(id)) else { return };
        let e = &mut entities[i];
        let Some(a) = e.body2.as_mut().and_then(|b| b.ahead.as_mut()) else { return };
        a.idle = 0.0;
        stride(e, &p.stage.solids, p.desc.canvas.gravity, dt, Part::Walk, events);
        press(e, &mut p.space, dt);
    }
}
