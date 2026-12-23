//! Autos von Mitspielern im Netz: Sie fahren nicht je Bild, sondern je Eingabe ihres Fahrers, beim Server genauso wie
//! bei ihm selbst. So stimmt beides überein, und niemand wartet auf die Leitung.
use super::{Vehicle, roll::Way};
use crate::{
    phys::{Crash, Trip},
    world::World,
};
use glam::{Quat, Vec3};

/// So lange ohne Eingabe, dann fährt es wieder wie jedes andere
const QUIET: f32 = 0.6;
/// Weiter gleitet das Bild nicht, dann springt es
const FAR: f32 = 6.0;

#[derive(Clone)]
pub struct Ahead {
    /// Hier nur vorausgesehen. Was wirklich geschah, sagt der Server
    pub guess: bool,
    /// Sekunden seit der letzten Eingabe
    idle: f32,
    /// Wände, die es dabei traf, und wie viel Tempo es an ihnen verlor
    pub(super) knocks: Vec<Crash>,
    pub(super) lost: f32,
    /// Nach einer Berichtigung: So weit neben seinem wahren Ort zeigt es das Bild noch
    slip: Option<(Vec3, Quat)>,
}
impl Ahead {
    fn new(guess: bool) -> Self {
        Self { guess, idle: 0.0, knocks: vec![], lost: 0.0, slip: None }
    }
}
impl Vehicle {
    /// Wo es zu sehen ist
    pub fn pose(&self) -> (Vec3, Quat) {
        let (pos, rot) = (self.car.origin(), self.car.s.rot);
        let slip = self.ahead.as_ref().and_then(|a| a.slip);
        slip.map_or((pos, rot), |(way, turn)| (pos + way, (turn * rot).normalize()))
    }
    /// Von `from` aus soll das Bild zum wahren Ort gleiten
    pub fn glide(&mut self, from: (Vec3, Quat)) {
        let (pos, rot) = (self.car.origin(), self.car.s.rot);
        let Some(a) = &mut self.ahead else { return };
        let near = from.0.distance(pos) < FAR;
        a.slip = near.then(|| (from.0 - pos, (from.1 * rot.inverse()).normalize()));
    }
    /// `ease`: was vom Weg dorthin übrig bleibt
    pub fn ease(&mut self, ease: f32) {
        let Some(a) = &mut self.ahead else { return };
        let less = a.slip.map(|(way, turn)| (way * ease, Quat::IDENTITY.slerp(turn, ease)));
        a.slip = less.filter(|(way, turn)| way.length_squared() > 1e-7 || turn.w.abs() < 0.999_999_9);
    }
    /// Hat eine Eingabe es schon gefahren? Sonst fährt es mit allen anderen
    pub(super) fn steps_ahead(&mut self, dt: f32) -> bool {
        let Some(a) = &mut self.ahead else { return false };
        a.idle += dt;
        if a.idle > QUIET && !a.guess || self.driver.is_some() {
            self.ahead = None;
        }
        self.ahead.is_some()
    }
}
impl World {
    /// Ab jetzt fährt es je Eingabe. `guess`: nur vorausgesehen, dann stößt es hier niemanden an
    pub(crate) fn car_ahead(&mut self, id: u32, guess: bool) {
        let Some(v) = self.car_mut(id) else { return };
        v.led = false;
        if v.ahead.as_ref().is_none_or(|a| a.guess != guess) {
            v.ahead = Some(Box::new(Ahead::new(guess)));
            self.phys.car_alone(id, guess);
        }
    }
    /// Es gehört wieder dem Server (`led`) oder dieser Welt
    pub(crate) fn car_back(&mut self, id: u32, led: bool) {
        let Some(v) = self.car_mut(id) else { return };
        v.led = led;
        if v.ahead.take().is_some() {
            self.phys.car_alone(id, false);
        }
    }
    /// Eine Eingabe lang fahren, an Wänden entlang. `loose`: was beim Server nachgibt, auch wenn es hier feststeht.
    /// `again`: Das gab es schon einmal zu sehen und zu hören
    pub(crate) fn drive_car(&mut self, id: u32, dt: f32, again: bool, loose: &dyn Fn(u32) -> bool) {
        let Some(mut g) = self.garage.take() else { return };
        let way = Way::new(&mut g, self);
        let mut now = None;
        if let Some(v) = g.cars.get_mut(&id).filter(|v| !v.led && v.ahead.is_some()) {
            let from = (v.car.origin(), v.car.s.rot);
            way.step(v, &g.known, self, dt);
            let to = (v.car.origin(), v.car.s.rot);
            // Umgesetzt, nicht gefahren
            let from = if v.car.out.mended { to } else { from };
            let (vel, spin) = (v.car.s.vel, v.car.s.spin);
            if let Some(s) = self.phys.car_trip(id, &v.make.desc, &Trip { from, to, vel, spin, dt }, loose) {
                v.knock(s.vel - vel, s.spin - spin, g.help);
                v.car.shift_to(s.to.0, s.to.1);
                if let Some(a) = v.ahead.as_mut().filter(|_| !again) {
                    a.lost = a.lost.max(vel.distance(s.vel));
                    a.knocks.extend(s.hits);
                }
            }
            v.ahead.iter_mut().for_each(|a| a.idle = 0.0);
            now = Some((v.car.origin(), v.car.s.rot));
        }
        way.done(&mut g, self);
        self.garage = Some(g);
        if let (Some((pos, rot)), Some(e)) = (now, self.get_mut(id)) {
            (e.pos, e.rot) = (pos, rot);
        }
    }
}
