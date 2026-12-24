//! Läufer von Mitspielern im Netz: Sie gehen nicht je Bild, sondern je Eingabe ihres Spielers, beim Server genauso wie
//! bei ihm selbst. So stimmt beides überein, und niemand wartet auf die Leitung.
use super::bodies::{Body2, Part, press, stride};
use crate::world::{Entity, World};
use glam::Vec2;

/// So lange ohne Eingabe, dann geht er wieder wie jeder andere
const QUIET: f32 = 0.6;
/// Weiter gleitet das Bild nicht, dann springt es
const FAR: f32 = 3.0;

#[derive(Clone)]
pub struct Ahead {
    /// Hier nur vorausgesehen. Was wirklich geschah, sagt der Server
    guess: bool,
    /// Sekunden seit der letzten Eingabe
    idle: f32,
    /// Nach einer Berichtigung: So weit neben seinem wahren Ort zeigt es das Bild noch
    slip: Vec2,
}
impl Body2 {
    /// Geht er je Eingabe? Dann fährt er in diesem Bild nur noch mit dem Boden mit
    pub(super) fn steps_ahead(&mut self, dt: f32) -> bool {
        let Some(a) = &mut self.ahead else { return false };
        a.idle += dt;
        if a.idle > QUIET && !a.guess {
            self.ahead = None;
        }
        self.ahead.is_some()
    }
    /// `ease`: was vom Weg zum wahren Ort übrig bleibt
    pub(crate) fn ease(&mut self, ease: f32) {
        if let Some(a) = &mut self.ahead {
            a.slip *= ease;
            if a.slip.length_squared() < 1e-7 {
                a.slip = Vec2::ZERO;
            }
        }
    }
    /// So weit daneben war er eben noch zu sehen. Von dort gleitet das Bild zum wahren Ort
    pub(crate) fn glide(&mut self, by: Vec2) {
        if let Some(a) = &mut self.ahead {
            a.slip = if by.length() < FAR { by } else { Vec2::ZERO };
        }
    }
}
impl Entity {
    /// So weit neben seinem Ort ist es zu sehen
    pub(crate) fn slip2(&self) -> Vec2 {
        self.body2.as_ref().and_then(|b| b.ahead.as_ref()).map_or(Vec2::ZERO, |a| a.slip)
    }
}
impl World {
    /// Ab jetzt geht dieser Läufer je Eingabe. `guess`: nur vorausgesehen
    pub(crate) fn ahead2(&mut self, id: u32, guess: bool) {
        let body = self.get_mut(id).and_then(|e| e.body2.as_mut());
        let Some(b) = body.filter(|b| b.mover.is_some()) else { return };
        b.led = false;
        if b.ahead.as_ref().is_none_or(|a| a.guess != guess) {
            b.ahead = Some(Ahead { guess, idle: 0.0, slip: Vec2::ZERO });
        }
    }
    /// Eine Eingabe lang gehen, zwischen allem, was so steht wie am Ende des letzten Bildes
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
