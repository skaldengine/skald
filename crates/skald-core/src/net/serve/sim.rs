//! Die Simulation der Szene für alle: Der Server rechnet, jeder Gast hört, was sich änderte, Nahes zuerst. Worum Gäste
//! bitten, wartet hier, bis das Skript gefragt ist.
use super::super::{Net, letters::Letter};
use crate::{sim::Changed, world::World};
use glam::Vec2;
use skald_sim::share::{EVERY, Viewer, Wish};
use std::mem::take;

/// So viele Bitten eines Gastes warten höchstens
const MANY: usize = 256;
/// So viele davon kommen in einem Bild dran: Auch wer hundert Straßen auf einmal will, hält niemanden auf
const AT_ONCE: usize = 8;
/// Dieser Teil der Leitung gehört ihr höchstens: Figuren und Nachrichten brauchen den Rest
const PART: f64 = 0.5;

#[derive(Default)]
pub struct Asked {
    /// Wann das nächste Paket fällig ist, Sekunden der Stage
    due: f64,
    /// Plätze, die alles noch einmal brauchen
    anew: Vec<usize>,
    /// Und die, die nicht mehr selbst mitrechnen wollen
    news: Vec<usize>,
    wishes: Vec<(usize, Wish)>,
}
impl Asked {
    /// Er weiß nichts mehr
    pub(super) fn anew(&mut self, seat: usize) {
        if !self.anew.contains(&seat) {
            self.anew.push(seat);
        }
        self.wishes.retain(|w| w.0 != seat);
    }
}
impl Net {
    /// Bitten, die jetzt dran sind, jeder Gast in seiner Reihenfolge
    pub fn wishes(&mut self) -> Vec<(usize, Wish)> {
        let Some(s) = self.role.serve().filter(|s| !s.sim.wishes.is_empty()) else { return vec![] };
        let (seats, mut had) = (&s.seats, vec![0_usize; s.seats.len()]);
        // Wer inzwischen ging, will nichts mehr
        let all = std::mem::take(&mut s.sim.wishes).into_iter().filter(|w| seats[w.0].ready);
        let (now, later) = all.partition(|w| {
            let turn = had[w.0] < AT_ONCE;
            had[w.0] += w.1.heavy();
            turn
        });
        s.sim.wishes = later;
        now
    }
    /// Eine Bitte ist da. Gibt zurück, wie sehr sie dem Gast angekreidet wird
    pub(super) fn wished(&mut self, k: usize, b: &[u8]) -> f32 {
        let Some(s) = self.role.serve() else { return 0.0 };
        if !s.seats[k].ready {
            // Noch aus der vorigen Szene
            return 0.0;
        }
        match Wish::open(b) {
            Err(_) => 20.0,
            Ok(Wish::Again) => {
                s.sim.anew(k);
                1.0
            }
            Ok(Wish::News) => {
                s.sim.news.push(k);
                1.0
            }
            Ok(w) => {
                let mut mine = s.sim.wishes.iter_mut().filter(|o| o.0 == k);
                // Eine große Gruppe kommt in Stücken und soll trotzdem zusammen gehen
                if mine.next_back().is_some_and(|o| o.1.join(&w)) {
                    return 0.01;
                }
                if s.sim.wishes.iter().filter(|o| o.0 == k).map(|o| o.1.heavy()).sum::<usize>() >= MANY {
                    return 0.5;
                }
                s.sim.wishes.push((k, w));
                // So wenig, dass auch jemand davonkommt, der ein Heer dem Zeiger nachschickt
                0.01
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
            w.sim.iter_mut().for_each(|l| l.share.end(&mut l.sim));
            return;
        }
        if secs + 1e-4 < s.sim.due {
            return;
        }
        let d = d.share();
        let gone: Vec<usize> = reads(false).collect();
        let who = Changed { gone, anew: take(&mut s.sim.anew), news: take(&mut s.sim.news) };
        s.sim.due = secs + EVERY as f64;
        let eyes: Vec<Option<Vec2>> = all.iter().map(|k| self.eye_of(w, *k).map(|e| Vec2::new(e.0.x, e.0.z))).collect();
        let (Some(l), Some(s)) = (&mut w.sim, self.role.serve()) else { return };
        l.share.look(&mut l.sim, &d, who);
        for (seat, eye) in all.into_iter().zip(eyes) {
            let Some(c) = s.door.conn(seat) else { continue };
            let bytes = ((c.pace.rate * PART).min(d.budget as f64 * 1000.0) * EVERY as f64) as usize;
            if c.backlog() > bytes {
                // Das Vorige ist noch unterwegs. Was wartet, kommt danach in einem
                continue;
            }
            match l.share.pack(&mut l.sim, Viewer { seat, eye, bytes }) {
                Ok(b) => s.write(seat, &Letter::Sim(b).write(&self.rules)),
                Err(e) => log::error!("net: the simulation cannot be sent: {e:#}"),
            }
        }
    }
}
