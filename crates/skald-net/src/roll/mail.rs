//! Eingaben hin und her schicken, die ganze Runde für späte Gäste, und die Uhren gleich halten.
use super::{Beat, Roll, Track};
use crate::{
    bits::{Bad, Got, Reader, Writer},
    line::{SEC, Time},
};

/// Was der Gastgeber über einen Gast weiß
#[derive(Clone, Default)]
pub(crate) struct Peer {
    /// Bis wohin er die Eingaben jedes Platzes hat. Leer: Er rechnet noch nicht mit
    have: Vec<u32>,
    /// Neueste Eingabe minus dem Schritt, für den sie spätestens kommen musste
    margin: i32,
}
/// Takt des Gastes
#[derive(Default)]
pub(crate) struct Pulse {
    /// Schritt des Gastgebers minus eigene Zeit in Schritten
    ahead: Option<f64>,
    /// So viele Schritte läuft der Gast voraus, weil seine Eingaben sonst zu spät kämen
    lead: f64,
}
/// Schritte je Platz und Paket
const RUN: u32 = 90;

impl Roll {
    /// Gast: eigene Eingaben und was er schon hat
    pub fn write_guest(&self, w: &mut Writer) {
        let low = self.sure();
        w.put(low, 32);
        self.tracks.iter().for_each(|t| w.small(t.have - low));
        let me = self.me.and_then(|m| self.tracks.get(m));
        let n = self.own.len().min(RUN as usize);
        w.small(n as u32);
        let mut old = me
            .map(|t| t.have)
            .and_then(|h| h.checked_sub(1))
            .map_or(super::track::blank(), |h| self.tracks[self.me.unwrap_or(0)].at(h));
        for b in self.own.range(..n) {
            b.write(w, &old);
            old = b.clone();
        }
    }
    /// Gastgeber: Post vom Platz `k`
    pub fn read_guest(&mut self, k: usize, r: &mut Reader) -> Got<()> {
        let low = r.get(32)?;
        let have = (0..self.tracks.len()).map(|_| Ok(low.saturating_add(r.small()?))).collect::<Got<Vec<_>>>()?;
        if have.iter().zip(&self.tracks).any(|(h, t)| *h > t.have) {
            return Err(Bad("input from the future"));
        }
        let n = r.small()?;
        if n > RUN {
            return Err(Bad("too much input"));
        }
        let start = have[k];
        let mut old = start.checked_sub(1).map_or(super::track::blank(), |t| self.tracks[k].at(t));
        let limit = self.tick + super::DEEP;
        for t in start..start + n {
            let b = Beat::read(r, &old)?;
            if t == self.tracks[k].have && t < limit && !self.away[k] {
                // Ob er da ist, bestimmt nur der Gastgeber
                self.fix(k, Beat { here: true, ..b.clone() });
            }
            old = b;
        }
        let margin = (start + n) as i32 - self.tick.saturating_sub(self.window) as i32;
        if let Some(p) = &mut self.peers[k] {
            p.margin = if p.have.is_empty() { margin } else { margin.min(p.margin + 1) };
            if p.have.is_empty() || p.have.iter().zip(&have).all(|(a, b)| a <= b) {
                p.have = have;
            }
        }
        Ok(())
    }
    /// Gastgeber: alles, was dem Gast auf Platz `k` fehlt. `None`: Er rechnet noch nicht mit
    pub fn write_host(&self, k: usize, w: &mut Writer) -> Option<()> {
        let p = self.peers[k].as_ref().filter(|p| !p.have.is_empty())?;
        w.put(self.tick, 32);
        w.signed(p.margin);
        let low = p.have.iter().copied().min().unwrap_or(0);
        w.put(low, 32);
        for (h, t) in p.have.iter().zip(&self.tracks) {
            let to = t.have.min(h + RUN);
            w.small(h - low);
            w.small(to - h);
            t.write(w, *h, to);
        }
        Some(())
    }
    /// Gast: Post vom Gastgeber
    pub fn read_host(&mut self, r: &mut Reader, now: Time, rtt: Time, rate: f64) -> Got<()> {
        let tick = r.get(32)?;
        // Weiter weg zählt es nicht, und mit jeder Zahl lässt sich dann rechnen
        let margin = r.signed()?.clamp(-600, 600);
        let low = r.get(32)?;
        for k in 0..self.tracks.len() {
            let from = low.checked_add(r.small()?).ok_or(Bad("input"))?;
            let n = r.small()?;
            if n > RUN {
                return Err(Bad("too much input"));
            }
            // In eine Kopie lesen, dann eins nach dem anderen festlegen
            let mut t = self.tracks[k].clone_tail();
            t.read(r, from, from.saturating_add(n))?;
            for s in self.tracks[k].have..t.have {
                self.fix(k, t.at(s));
            }
        }
        let p = &mut self.pulse;
        let a = tick as f64 + rtt as f64 / 2.0 / SEC as f64 * rate - now as f64 / SEC as f64 * rate;
        p.ahead = Some(p.ahead.filter(|o| (o - a).abs() < 30.0).map_or(a, |o| o + (a - o) * 0.05));
        // Zwei Schritte Luft
        if margin < 2 {
            p.lead = (p.lead + 0.1 * (2.0 - margin as f64)).min(30.0);
        } else if margin > 4 {
            p.lead = (p.lead - 0.02).max(0.0);
        }
        Ok(())
    }
    /// Gast: Wie viele Schritte er gegenüber dem Soll zurückliegt, negativ = zu weit
    pub fn behind(&self, now: Time, rate: f64) -> Option<f64> {
        let p = &self.pulse;
        p.ahead.map(|a| a + now as f64 / SEC as f64 * rate + p.lead - self.tick as f64)
    }
    /// Alle Eingaben der Runde bis dahin, wo sie bei allen feststehen
    pub fn write_round(&self) -> (u32, Vec<u8>) {
        let (to, mut w) = (self.sure(), Writer::new());
        self.tracks.iter().for_each(|t| t.write(&mut w, 0, to));
        (to, w.done())
    }
    /// Später Gast: die Runde übernehmen. Gerechnet ist damit noch nichts
    pub fn read_round(&mut self, to: u32, data: &[u8]) -> Got<()> {
        // Zwei Tage sind keine Runde mehr
        if to > 1 << 24 {
            return Err(Bad("a round without an end"));
        }
        let mut r = Reader::new(data);
        for t in &mut self.tracks {
            *t = Track::default();
            t.read(&mut r, 0, to)?;
        }
        self.again();
        Ok(())
    }
    /// Alles noch einmal von vorn rechnen
    pub fn again(&mut self) {
        self.own.clear();
        self.used.clear();
        (self.tick, self.wrong) = (0, None);
    }
}
impl Track {
    /// Nur das Ende, mehr braucht das Lesen nicht
    fn clone_tail(&self) -> Self {
        let mut t = Self::default();
        t.have = self.have;
        let from = self.have.saturating_sub(super::DEEP * 4);
        t.start(from, self);
        t
    }
}
