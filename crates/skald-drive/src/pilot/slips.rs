//! Fehler: was ein Fahrer falsch macht, und wie er wieder freikommt.
use super::Pilot;
use crate::{Car, Pedals};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) enum Slip {
    None,
    /// Bremst zu spät
    Late,
    /// Kommt von der Linie ab
    Wide,
    /// Geht vom Gas
    Lift,
    /// Gibt in der Kurve zu viel Gas
    Boot,
    /// Tritt beim Bremsen voll zu
    Panic,
}
impl Pilot {
    pub(super) fn err(&mut self, dt: f32, v: f32, pressed: bool) {
        self.left -= dt;
        if self.left > 0.0 {
            return;
        }
        self.slip = Slip::None;
        if v < 12.0 {
            return;
        }
        let often = self.mood.mistakes * if pressed { 0.12 } else { 0.05 };
        if self.roll() < often * dt {
            let kind = self.roll();
            self.slip = match kind {
                ..0.35 => Slip::Late,
                ..0.6 => Slip::Wide,
                ..0.75 => Slip::Lift,
                ..0.9 => Slip::Boot,
                _ => Slip::Panic,
            };
            self.left = 0.8 + self.roll() * 1.6;
        }
    }
    /// Was die Füße dabei falsch machen. `k`: Krümmung hier
    pub(super) fn blunder(&self, p: &mut Pedals, v: f32, k: f32) {
        match self.slip {
            Slip::Lift if v > 12.0 => p.throttle = 0.0,
            // Zu früh und zu viel: Je nach Auto schiebt es nach außen oder das Heck kommt
            Slip::Boot if k.abs() > 0.004 && p.brake < 0.05 => p.throttle = 1.0,
            Slip::Panic if p.brake > 0.15 => p.brake = 1.0,
            _ => (),
        }
    }
    /// Festgefahren: ein Stück zurück und noch einmal. `other`: Abstand zu einem, der vor ihm steht
    pub(super) fn free(&mut self, p: &mut Pedals, car: &Car, target: f32, other: Option<f32>, behind: bool, dt: f32) {
        let (v, long) = (car.speed(), car.desc.size[0]);
        if self.back > 0.0 {
            self.back -= dt;
            let (mut steer, mut brake) = (-p.steer, 0.8);
            if self.round {
                // Gerade zurück, bis der Bogen um den anderen herum passt, und nicht in den nächsten hinein
                (steer, brake) = (0.0, if v < -2.5 { 0.0 } else { brake });
                if behind || other.is_none_or(|d| d > long * 1.5) {
                    self.back = 0.0;
                }
            }
            *p = Pedals { brake, steer, pilot: true, ..Default::default() };
            return;
        }
        let stands = v.abs() < 1.2 && target > 3.0;
        let over = car.s.down || car.s.rot.mul_vec3(Vec3::Y).y < 0.3;
        self.stuck = if stands { self.stuck + dt } else { (self.stuck - dt * 2.0).max(0.0) };
        // Auf dem Dach geht gar nichts mehr
        self.lost = if over {
            self.lost + dt * 3.0
        } else if stands {
            self.lost + dt
        } else if v > 4.0 {
            0.0
        } else {
            self.lost
        };
        if self.stuck > 2.2 && (!behind || self.stuck > 6.0) {
            self.round = !behind && other.is_some_and(|d| d < long);
            (self.stuck, self.back) = (0.0, if self.round { 5.0 } else { 1.8 });
        }
    }
}
