//! Beim Gast: Die Simulation der Szene folgt der des Servers, und was der Spieler an ihr ändern will, ist eine Bitte.
use super::super::{Net, letters::Letter};
use crate::world::World;
use skald_net::{
    conn::{Conn, TALK},
    line::{MS, Time},
};

/// Öfter gehen keine Bitten hinaus. Wer ein Heer dem Zeiger nachschickt, bittet nur um den letzten Ort
const PAUSE: Time = 100 * MS;
/// Wartet noch so viel, ist die Leitung zu eng für mehr
const FULL: usize = 1 << 16;

impl Net {
    /// Vor dem Skript: einordnen, was kam
    pub(super) fn hear_sim(&mut self, w: &mut World) {
        let Some(f) = self.role.follow() else { return };
        let all = std::mem::take(&mut f.sims);
        if !all.is_empty() {
            w.hear_sim(&all);
        }
    }
    /// Nach dem Schritt: Bitten zum Server
    pub(in crate::net) fn ask_sim(&mut self, w: &mut World) {
        let now = self.now;
        let (Some(l), Some(f)) = (&mut w.sim, self.role.follow()) else { return };
        let busy = |c: &mut Conn| c.backlog() > FULL;
        if now.saturating_sub(f.wished) < PAUSE || f.door.conn().is_some_and(busy) {
            return;
        }
        let all = l.share.asks();
        let (Some(_), Some(c)) = (f.here, f.door.conn()) else { return };
        for wish in all {
            f.wished = now;
            match wish.pack() {
                Ok(parts) => parts.into_iter().for_each(|b| {
                    c.write(TALK, &Letter::Sim(b).write(&self.rules));
                }),
                Err(e) => l.share.deny(&wish, e.to_string()),
            }
        }
    }
}
