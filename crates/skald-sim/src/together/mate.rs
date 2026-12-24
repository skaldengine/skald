//! Beim Gast: lädt den Spielstand des Servers, holt nach, was seitdem geschah, und rechnet dann mit. Er geht nie über
//! den Schritt hinaus, bis zu dem er alle Befehle kennt.
use super::{DAMAGED, Head, LARGEST, MAGIC, Start, files, sums};
use crate::{
    Sim,
    deed::Deed,
    save::pack::Body,
    share::{BEHIND, Heard, Wish},
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// So lange rechnet er in einem Bild höchstens nach
const AT_ONCE: Duration = Duration::from_millis(8);
/// Nach so vielen Sekunden Nachholen wird es weniger, oder er gibt auf
const PATIENCE: f32 = 15.0;
/// So oft darf etwas anderes herauskommen, bis er nicht mehr selbst rechnet
const TRIES: u32 = 3;
/// Danach gilt, was war, als verziehen
const GOOD: u32 = 200;
/// Mehr Schritte rechnet er nicht nach, wenn der Server weg ist
const REST: u32 = 4096;

#[derive(Default)]
pub struct Mate {
    /// Der Spielstand des Servers ist da
    pub started: bool,
    /// Abgelehnte Bitten: worum es ging und warum nicht
    pub refused: Vec<(String, String)>,
    /// Was geladen wird, und was davon schon da ist
    load: Option<(Start, Vec<u8>)>,
    deeds: VecDeque<(u32, Deed)>,
    sums: VecDeque<(u32, Vec<u32>)>,
    until: u32,
    /// Schritt, bei dem der Server jetzt etwa ist, und wo diese Seite steht
    there: f64,
    here: f64,
    /// Warum es so nicht weitergeht, und worum darum zu bitten ist
    trouble: Option<(String, Wish)>,
    /// Gebeten ist schon. Was bis zur Antwort kommt, zählt nicht mehr
    asked: bool,
    misses: u32,
    good: u32,
    /// So lange holt er schon nach, und wie viele Schritte am Anfang fehlten
    slow: (f32, f64),
}
impl Mate {
    /// Ein Paket. [`Heard::Anew`]: Die Stadt des Servers steht jetzt da
    pub fn hear(&mut self, s: &mut Sim, b: &[u8]) -> Result<Heard> {
        let (piece, mut head) = open(b)?;
        self.refused.append(&mut head.refused);
        if let Some(st) = head.start {
            *self = Self { misses: self.misses, refused: std::mem::take(&mut self.refused), ..Self::default() };
            if st.files != files(s) {
                self.ask("the server has other files or another version of the game", Wish::News);
                return Ok(Heard::More);
            }
            ensure!(st.size as usize <= LARGEST, DAMAGED);
            self.load = Some((st, Vec::with_capacity(st.size as usize)));
        } else if !self.started && self.load.is_none() {
            return Ok(if self.asked { Heard::More } else { Heard::Lost });
        }
        self.deeds.extend(head.deeds);
        self.sums.extend(head.sums);
        self.until = self.until.max(head.until);
        let full = self.load.as_mut().is_some_and(|(st, all)| {
            all.extend_from_slice(piece);
            all.len() >= st.size as usize
        });
        let first = full
            && self.load.take().is_some_and(|(_, all)| {
                let new = Sim::join(s.desc.clone(), &all, LARGEST);
                match new {
                    Ok(new) => *s = new,
                    Err(e) => {
                        self.ask(&format!("the saved simulation of the server cannot be used: {e:#}"), Wish::News)
                    }
                }
                !self.asked
            });
        if first {
            (self.started, s.led, self.here) = (true, true, s.clock.tick as f64);
        }
        if !self.started {
            return Ok(Heard::More);
        }
        ensure!(head.speed.is_finite(), DAMAGED);
        (s.clock.speed, s.clock.paused) = (head.speed.clamp(0.0, 1000.0), head.paused);
        // Pakete schwanken: Eine kleine Abweichung wird nur nach und nach geglaubt
        let off = head.tick as f64 - self.there;
        let far = first || head.paused || off.abs() > 8.0 + pace(s) * 2.0;
        self.there += off * if far { 1.0 } else { 0.2 };
        Ok(if first { Heard::Anew } else { Heard::More })
    }
    fn ask(&mut self, why: &str, wish: Wish) {
        if !self.asked {
            (self.trouble, self.asked) = (Some((why.into(), wish)), true);
        }
    }
    /// Einmal: warum es so nicht weitergeht und worum darum zu bitten ist
    pub fn trouble(&mut self) -> Option<(String, Wish)> {
        self.trouble.take()
    }
    /// Wie viel vom Spielstand des Servers schon da ist, 0 bis 1
    pub fn loaded(&self) -> f32 {
        let part = |l: &(Start, Vec<u8>)| l.1.len() as f32 / l.0.size.max(1) as f32;
        if self.started { 1.0 } else { self.load.as_ref().map_or(0.0, part) }
    }
    /// Ein Bild weiter. Gibt zurück, wie viele Schritte das waren
    pub fn advance(&mut self, s: &mut Sim, dt: f32) -> u32 {
        if !self.started {
            return 0;
        }
        let (pace, sec, old) = (pace(s), dt as f64, s.clock.tick);
        self.there += pace * sec;
        let off = (self.there - pace * BEHIND as f64).min(self.until as f64) - self.here;
        self.here += if off.abs() > 4.0 + pace * 3.0 {
            off.max(0.0)
        } else if pace == 0.0 {
            // Angehalten: den letzten Rest noch gehen
            off.clamp(0.0, sec * (4.0 + off.abs() * 2.0))
        } else {
            pace * sec * (1.0 + (off / (1.0 + pace)).clamp(-0.3, 0.3))
        };
        self.here = self.here.min(self.until as f64).max(old as f64);
        let goal = (self.here + 1e-6) as u32;
        let start = Instant::now();
        self.catch_up(s, |s| s.clock.tick < goal && start.elapsed() < AT_ONCE);
        let n = s.clock.tick - old;
        if goal - old > 40 + (pace * 2.0) as u32 {
            // Was war, während er nachholte, ist keine Nachricht mehr
            s.events.clear();
        }
        if s.clock.tick < goal {
            self.here = s.clock.tick as f64;
            self.lag(goal - s.clock.tick, dt);
        } else {
            self.slow = (0.0, 0.0);
        }
        let part = (self.here - s.clock.tick as f64).clamp(0.0, 0.999) as f32;
        s.clock.restore(s.clock.tick, [s.clock.speed, s.clock.paused as u32 as f32, part * s.stage.tick]);
        n
    }
    /// Befehle und Schritte in der Reihenfolge des Servers. Was nach einem Schritt befohlen wurde, geschieht sofort
    fn catch_up(&mut self, s: &mut Sim, mut more: impl FnMut(&Sim) -> bool) {
        loop {
            while self.deeds.front().is_some_and(|d| d.0 <= s.clock.tick) {
                if let Some((_, d)) = self.deeds.pop_front() {
                    // Was dort misslang, misslingt auch hier
                    let _ = s.act(&d);
                }
            }
            if !more(s) {
                return;
            }
            s.step();
            self.compare(s);
        }
    }
    fn compare(&mut self, s: &Sim) {
        let now = s.clock.tick;
        while self.sums.front().is_some_and(|c| c.0 < now) {
            self.sums.pop_front();
        }
        if self.asked || self.sums.front().is_none_or(|c| c.0 > now) {
            return;
        }
        let Some((_, want)) = self.sums.pop_front() else { return };
        let own = sums::sums(s);
        let Some(k) = (0..own.len().max(want.len())).find(|k| own.get(*k) != want.get(*k)) else {
            self.good += 1;
            if self.good >= GOOD {
                (self.good, self.misses) = (0, 0);
            }
            return;
        };
        (self.good, self.misses) = (0, self.misses + 1);
        let what = format!("after step {now} the server has something else for {}", sums::name(s, k));
        self.ask(&what, if self.misses < TRIES { Wish::Again } else { Wish::News });
    }
    /// Er kommt nicht hinterher. Wird es nicht weniger, rechnet besser nur der Server
    fn lag(&mut self, missing: u32, dt: f32) {
        let missing = missing as f64;
        if self.slow.0 == 0.0 {
            self.slow.1 = missing;
        }
        self.slow.0 += dt.max(1e-6);
        if self.slow.0 > PATIENCE {
            if missing > self.slow.1 * 0.8 {
                self.ask("this computer is too slow to calculate along", Wish::News);
            }
            self.slow = (0.0, 0.0);
        }
    }
    /// Der Server ist weg: noch bis dahin, wohin er alle Befehle kennt, dann allein weiter
    pub fn take_over(mut self, s: &mut Sim) {
        if self.started {
            let end = self.until.min(s.clock.tick.saturating_add(REST));
            self.catch_up(s, |s| s.clock.tick < end);
        }
        s.led = false;
    }
    /// Ab jetzt sagt jemand anderes, wie es dort aussieht
    pub fn end(self, s: &mut Sim) -> Vec<(String, String)> {
        s.led = false;
        self.refused
    }
}
/// Schritte je Sekunde beim Server
fn pace(s: &Sim) -> f64 {
    if s.clock.paused { 0.0 } else { s.clock.speed as f64 / s.stage.tick as f64 }
}
/// Das Stück Spielstand und was im Kopf steht
fn open(b: &[u8]) -> Result<(&[u8], Head)> {
    ensure!(b.starts_with(MAGIC), DAMAGED);
    let n = u32::from_le_bytes(b.get(8..12).context(DAMAGED)?.try_into()?) as usize;
    let (piece, rest) = b[12..].split_at_checked(n).context(DAMAGED)?;
    let mut body = Body::open(rest, LARGEST)?;
    let n = u32::from_le_bytes(body.text(4)?.try_into()?) as usize;
    let mut head: Head = serde_json::from_slice(body.text(n)?).context(DAMAGED)?;
    for (_, d) in &mut head.deeds {
        if let Deed::Write { rows, vals, .. } = d {
            *vals = body.column(*rows as usize)?;
        }
    }
    Ok((piece, head))
}
