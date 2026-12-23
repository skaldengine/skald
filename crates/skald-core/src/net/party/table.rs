//! Eine Runde, an der jemand mit am Tisch sitzt: für den Editor. Die Uhr ist die des Bildschirms, und wer gezeigt wird,
//! rechnet genau ein Bild je Bild.
use super::{Member, Party};
use crate::{assets::Assets, input::Input};
use anyhow::{Context, Result};
use skald_net::line::{Quality, SEC, Time};

/// Was in einem Bild geschieht
pub struct Turn {
    /// Wer gezeigt wird: 0 ist der Server, dann die Mitspieler
    pub who: usize,
    pub keys: Input,
    /// Alle Mitspieler drücken dasselbe
    pub same: bool,
    pub out: [u32; 2],
}

impl Party {
    pub fn member(&mut self, who: usize) -> Option<&mut Member> {
        who.checked_sub(1).map_or(Some(&mut self.host), |k| self.guests.get_mut(k))
    }
    /// Alle rechnen mit sechzig Bildern statt mit verschiedenen: Hier zählt, was es kostet
    pub fn even(&mut self) {
        self.guests.iter_mut().for_each(|g| g.frame = SEC / 60);
    }
    /// Die Leitung aller Mitspieler, auch mitten im Spiel
    pub fn weather(&mut self, q: Quality) {
        self.guests.iter().for_each(|g| self.air.set(g.at, q));
    }
    /// `keys.dt` Sekunden weiter. Was der Gezeigte hören soll, bleibt in seiner Welt liegen
    pub fn turn(&mut self, a: &Assets, t: &Turn) -> Result<()> {
        let end = self.now + ((t.keys.dt * SEC as f32) as Time).max(1);
        let guests = 1..self.guests.len() + 1;
        self.host.game.world.borrow_mut().seen = t.who == 0;
        // Wer jetzt genau am Ende rechnet, ist in `until` nicht an der Reihe
        let last: Vec<usize> = (0..guests.end).filter(|k| *k == t.who || t.same && guests.contains(k)).collect();
        for k in &last {
            self.member(*k).unwrap().next = Time::MAX;
        }
        self.until(a, end)?;
        self.air.advance(end);
        for k in last {
            let m = self.member(k).unwrap();
            m.tick(a, end, t.keys.clone(), t.out, k == t.who).with_context(|| match k {
                0 => "server".into(),
                k => format!("player {k}"),
            })?;
            m.next = end + m.frame;
            if k == 0 {
                self.remember()?;
            }
        }
        Ok(())
    }
}
