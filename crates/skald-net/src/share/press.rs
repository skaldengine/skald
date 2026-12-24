//! Eingaben eines Mitspielers auf dem Weg zum Server. Jedes Paket enthält alle, die der Server noch nicht bestätigt hat,
//! deshalb kostet ein verlorenes nichts.
use crate::bits::{Bad, Got, Reader, Writer};
use std::collections::VecDeque;

/// Einheit von `dt`: 1/16384 s
const UNIT: f32 = 16384.0;
/// Eingaben je Paket. Bei 144 Bildern reicht das für fast eine halbe Sekunde
pub(super) const MANY: usize = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Press {
    /// Fortlaufend, ab 1
    pub n: u32,
    pub dt: u16,
    pub mv: [i8; 2],
    /// Drehung in diesem Bild, Hundertstel Grad
    pub look: [i16; 2],
    /// Blick der Kamera: 65536 Schritte im Kreis, Neigung in Hundertstel Grad
    pub yaw: u16,
    pub pitch: i16,
    pub down: u128,
    pub pull: [u8; 4],
    pub wheel: i8,
    pub pad: bool,
    /// Welcher Augenblick der anderen dabei zu sehen war, Sechzehntel eines Schritts
    pub seen: u32,
}
impl Press {
    pub fn secs(&self) -> f32 {
        self.dt as f32 / UNIT
    }
    pub fn units(secs: f32) -> u16 {
        (secs * UNIT).round().clamp(1.0, 0.1 * UNIT) as u16
    }
    pub(crate) fn write(&self, w: &mut Writer, old: &Self) {
        let on = |w: &mut Writer, b: bool| {
            w.bit(b);
            b
        };
        if on(w, self.dt.abs_diff(old.dt) > 0) {
            w.put(self.dt as u32, 11);
        }
        if on(w, self.mv != old.mv) {
            self.mv.iter().for_each(|m| w.put(*m as u32, 8));
        }
        if on(w, self.look != old.look) {
            self.look.iter().for_each(|m| w.signed(*m as i32));
        }
        if on(w, (self.yaw, self.pitch) != (old.yaw, old.pitch)) {
            w.signed(self.yaw.wrapping_sub(old.yaw) as i16 as i32);
            w.signed(self.pitch as i32 - old.pitch as i32);
        }
        if on(w, self.down != old.down) {
            let d = self.down ^ old.down;
            w.small(d.count_ones());
            (0..128).filter(|k| d >> k & 1 == 1).for_each(|k| w.put(k, 7));
        }
        if on(w, (self.pull, self.wheel, self.pad) != (old.pull, old.wheel, old.pad)) {
            self.pull.iter().for_each(|p| w.put(*p as u32, 8));
            w.put(self.wheel as u32, 8);
            w.bit(self.pad);
        }
        w.signed(self.seen.wrapping_sub(old.seen) as i32);
    }
    pub(crate) fn read(r: &mut Reader, old: &Self) -> Got<Self> {
        let mut p = Self { n: old.n + 1, ..*old };
        if r.bit()? {
            p.dt = r.get(11)? as u16;
        }
        if r.bit()? {
            p.mv = [r.get(8)? as i8, r.get(8)? as i8];
        }
        if r.bit()? {
            let mut one = || i16::try_from(r.signed()?).map_err(|_| Bad("look"));
            p.look = [one()?, one()?];
        }
        if r.bit()? {
            p.yaw = p.yaw.wrapping_add(r.signed()? as u16);
            let pitch = (old.pitch as i32).wrapping_add(r.signed()?);
            p.pitch = i16::try_from(pitch).map_err(|_| Bad("pitch"))?;
        }
        if r.bit()? {
            let n = r.small()?;
            if n > 128 {
                return Err(Bad("buttons"));
            }
            for _ in 0..n {
                p.down ^= 1 << r.get(7)?;
            }
        }
        if r.bit()? {
            for b in &mut p.pull {
                *b = r.get(8)? as u8;
            }
            (p.wheel, p.pad) = (r.get(8)? as i8, r.bit()?);
        }
        p.seen = old.seen.wrapping_add(r.signed()? as u32);
        // Weiter als senkrecht blickt niemand
        let far = p.pitch.unsigned_abs() > 9000;
        if p.dt == 0 || p.dt as f32 > 0.1 * UNIT + 1.0 || p.mv.contains(&i8::MIN) || far {
            return Err(Bad("input"));
        }
        Ok(p)
    }
}
/// Die neuesten Eingaben, `list` mit fortlaufenden Nummern
pub fn write_presses(w: &mut Writer, list: &VecDeque<Press>) {
    let n = list.len().min(MANY);
    w.put(n as u32, 6);
    let mut old = Press::default();
    for (k, p) in list.range(list.len() - n..).enumerate() {
        if k == 0 {
            w.put(p.n, 32);
        }
        p.write(w, &old);
        old = *p;
    }
}
pub fn read_presses(r: &mut Reader) -> Got<Vec<Press>> {
    let n = r.get(6)?;
    if n == 0 {
        return Ok(vec![]);
    }
    let first = r.get(32)?.checked_sub(1).filter(|n| *n < u32::MAX / 2).ok_or(Bad("input"))?;
    let mut old = Press { n: first, ..Default::default() };
    (0..n)
        .map(|_| {
            old = Press::read(r, &old)?;
            Ok(old)
        })
        .collect()
}
/// Eingaben beim Server, die noch nicht dran waren. Die Zeit, die ein Mitspieler verlangt, bekommt er nur, wenn sie
/// wirklich vergangen ist
#[derive(Default)]
pub struct Queue {
    list: VecDeque<Press>,
    /// Zuletzt ausgeführt
    pub done: Press,
    bank: f32,
    /// Dauer dieses Schritts und was davon schon verbraucht ist
    step: f32,
    spent: f32,
    /// Sekunden ohne Eingabe
    pub idle: f32,
    /// Eingaben, für die keine Zeit war
    pub denied: u32,
    /// In diesem Schritt ausgeführt
    count: u32,
}
/// So viel Zeit darf sich ansammeln, wenn Pakete stocken
const SAVED: f32 = 0.15;
/// Mehr Eingaben rechnet der Server in einem Schritt für niemanden, auch wenn jede fast keine Zeit verlangt
const MOST: u32 = 32;
impl Queue {
    pub fn push(&mut self, all: Vec<Press>) {
        let last = self.list.back().map_or(self.done.n, |p| p.n);
        self.list.extend(all.into_iter().filter(|p| p.n > last));
        while self.list.len() > 2 * MANY {
            self.list.pop_front();
            self.denied += 1;
        }
    }
    /// Ein Schritt des Servers ist vergangen
    pub fn earn(&mut self, dt: f32) {
        self.bank = (self.bank + dt).min(SAVED);
        (self.step, self.spent, self.count) = (dt, 0.0, 0);
        self.idle += dt;
    }
    /// Was jetzt auszuführen ist
    pub fn pop(&mut self) -> Option<Press> {
        let p = *self.list.front().filter(|_| self.count < MOST)?;
        // Ein Hundertstel Nachsicht für ungleiche Uhren
        if self.bank * 1.01 + 0.002 < p.secs() {
            // Wer dauerhaft zu schnell ist, verliert die ältesten
            if self.list.iter().map(Press::secs).sum::<f32>() > 0.3 {
                self.list.pop_front();
                self.denied += 1;
            }
            return None;
        }
        // Nach einer Lücke wird gemächlich aufgeholt, sonst ruckt die Figur für alle anderen
        let waiting: f32 = self.list.iter().map(Press::secs).sum();
        if self.spent > 0.0 && self.spent + p.secs() > self.step * 1.7 && waiting < 0.1 {
            return None;
        }
        self.count += 1;
        self.spent += p.secs();
        self.bank -= p.secs();
        self.idle = 0.0;
        self.done = p;
        self.list.pop_front()
    }
    /// Der Mitspieler zählt von vorn, etwa nach einem Neustart. Wohin er blickte, bleibt
    pub fn restart(&mut self) {
        *self = Self { done: Press { n: 0, ..self.done }, idle: self.idle, ..Default::default() };
    }
    pub fn waiting(&self) -> usize {
        self.list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nobody_looks_further_than_straight_up() {
        let one = |pitch: i16| {
            let mut w = Writer::new();
            write_presses(&mut w, &VecDeque::from([Press { n: 1, dt: 100, pitch, ..Default::default() }]));
            let b = w.done();
            read_presses(&mut Reader::new(&b)).is_ok()
        };
        assert!(one(9000) && one(-9000) && !one(9001) && !one(i16::MIN));
    }
    /// Zehn Sekunden beim Server. `come`: wie viele Eingaben von 1/60 s in diesem Schritt ankommen. Gibt zurück, wie
    /// viel Zeit ausgeführt und wie oft etwas abgewiesen wurde
    fn ten_seconds(come: impl Fn(u32) -> u32) -> (f32, u32) {
        let (mut q, mut n, mut secs) = (Queue::default(), 0, 0.0);
        for step in 0..600 {
            let mut all = vec![];
            for _ in 0..come(step) {
                n += 1;
                all.push(Press { n, dt: Press::units(1.0 / 60.0), ..Default::default() });
            }
            q.push(all);
            q.earn(1.0 / 60.0);
            while let Some(p) = q.pop() {
                secs += p.secs();
            }
        }
        (secs, q.denied)
    }
    #[test]
    fn a_clock_twice_as_fast_gains_nothing() {
        let (secs, denied) = ten_seconds(|_| 2);
        assert!(secs < 10.3, "{secs} s");
        assert!(denied > 500, "{denied} refused");
    }
    #[test]
    fn a_line_that_stops_and_starts_loses_nothing() {
        // Achtmal nichts, dann alles auf einmal
        let (secs, denied) = ten_seconds(|step| if step % 9 == 8 { 9 } else { 0 });
        assert!(secs > 9.5, "{secs} s");
        assert_eq!(denied, 0);
    }
}
