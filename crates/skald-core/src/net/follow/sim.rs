//! Beim Gast: Die Simulation der Szene folgt der des Servers, und was der Spieler an ihr ändern will, ist eine Bitte.
use super::super::{Net, letters::Letter};
use crate::world::World;
use skald_net::conn::TALK;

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
        let (Some(l), Some(f)) = (&mut w.sim, self.role.follow()) else { return };
        let all = l.share.asks();
        let (Some(_), Some(c)) = (f.here, f.door.conn()) else { return };
        for wish in all {
            match serde_json::to_vec(&wish) {
                Ok(b) => {
                    c.write(TALK, &Letter::Sim(b).write(&self.rules));
                }
                Err(e) => log::error!("net: a request to the simulation cannot be sent: {e}"),
            }
        }
    }
}
