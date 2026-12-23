//! Die Simulation der Szene für alle: Der Server rechnet, jeder Gast hört, was sich änderte, Nahes zuerst. Worum Gäste
//! bitten, wartet hier, bis das Skript gefragt ist.
use super::super::{Net, letters::Letter};
use crate::world::World;
use glam::Vec2;
use skald_sim::share::{EVERY, Viewer, Wish};

/// So viele Bitten warten höchstens auf das nächste Bild
const MANY: usize = 256;
/// Bytes einer Bitte. Tausende Kennungen passen hinein
const LONG: usize = 1 << 18;
/// Dieser Teil der Leitung gehört ihr höchstens: Figuren und Nachrichten brauchen den Rest
const PART: f64 = 0.5;

#[derive(Default)]
pub struct Asked {
    /// Wann das nächste Paket fällig ist, Sekunden der Stage
    due: f64,
    /// Plätze, die alles noch einmal brauchen
    anew: Vec<usize>,
    wishes: Vec<(usize, Wish)>,
}
impl Asked {
    /// Er weiß nichts mehr
    pub(super) fn anew(&mut self, seat: usize) {
        self.anew.push(seat);
        self.wishes.retain(|w| w.0 != seat);
    }
}
impl Net {
    /// Bitten seit dem letzten Bild
    pub fn wishes(&mut self) -> Vec<(usize, Wish)> {
        self.role.serve().map(|s| std::mem::take(&mut s.sim.wishes)).unwrap_or_default()
    }
    /// Eine Bitte ist da. Gibt zurück, wie sehr sie dem Gast angekreidet wird
    pub(super) fn wished(&mut self, k: usize, b: &[u8]) -> f32 {
        let Some(s) = self.role.serve() else { return 0.0 };
        if !s.seats[k].ready {
            // Noch aus der vorigen Szene
            return 0.0;
        }
        if b.len() > LONG {
            return 20.0;
        }
        match serde_json::from_slice(b) {
            Err(_) => 20.0,
            Ok(Wish::Again) => {
                s.sim.anew(k);
                1.0
            }
            Ok(_) if s.sim.wishes.len() >= MANY => 0.5,
            Ok(w) => {
                s.sim.wishes.push((k, w));
                0.05
            }
        }
    }
    /// Nach dem Schritt
    pub(in crate::net) fn tell_sim(&mut self, w: &mut World) {
        let secs = self.stage.secs;
        let Some(s) = self.role.serve() else { return };
        let Some(d) = w.sim.as_ref().map(|l| &l.sim.desc).filter(|d| d.is_shared()) else { return };
        let reads = |on: bool| s.seats.iter().enumerate().filter(move |p| p.1.reads() == on).map(|p| p.0);
        let all: Vec<usize> = reads(true).collect();
        if all.is_empty() {
            w.sim.iter_mut().for_each(|l| l.share.end());
            return;
        }
        if secs + 1e-4 < s.sim.due {
            return;
        }
        let d = d.share();
        let gone: Vec<usize> = reads(false).chain(s.sim.anew.iter().copied()).collect();
        (s.sim.due, s.sim.anew) = (secs + EVERY as f64, vec![]);
        let eyes: Vec<Option<Vec2>> = all.iter().map(|k| self.eye_of(w, *k).map(|e| Vec2::new(e.0.x, e.0.z))).collect();
        let (Some(l), Some(s)) = (&mut w.sim, self.role.serve()) else { return };
        l.share.look(&l.sim, d.near, gone.into_iter());
        for (seat, eye) in all.into_iter().zip(eyes) {
            let Some(c) = s.door.conn(seat) else { continue };
            let bytes = ((c.pace.rate * PART).min(d.budget as f64 * 1000.0) * EVERY as f64) as usize;
            if c.backlog() > bytes {
                // Das Vorige ist noch unterwegs. Was wartet, kommt danach in einem
                continue;
            }
            match l.share.pack(&l.sim, Viewer { seat, eye, bytes }) {
                Ok(b) => s.write(seat, &Letter::Sim(b).write(&self.rules)),
                Err(e) => log::error!("net: the simulation cannot be sent: {e:#}"),
            }
        }
    }
}
