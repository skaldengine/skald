//! Laufzeit und Tempo. Die Rate richtet sich wie bei WebRTC (Google Congestion Control) nach Verlust und wachsender
//! Laufzeit: Unter 2 % Verlust geht es aufwärts, über 10 % abwärts. Einzelne verlorene Pakete bremsen nicht, sonst wäre
//! jedes Funknetz unspielbar.
use crate::line::{MS, SEC, Time};

/// Darunter sinkt die Rate nie, Bytes je Sekunde
const FLOOR: f64 = 12_000.0;
/// Steht so viel mehr in den Puffern unterwegs, ist die Leitung voll
const QUEUE: Time = 80 * MS;

#[derive(Default)]
pub(super) struct Clock {
    smooth: f64,
    var: f64,
    /// Kürzeste Laufzeit im jetzigen und im vorigen Abschnitt von zehn Sekunden
    low: [f64; 2],
    since: Time,
}
impl Clock {
    pub fn measure(&mut self, rtt: Time, now: Time) {
        let r = rtt.max(1) as f64;
        if self.smooth == 0.0 {
            (self.smooth, self.var, self.low) = (r, r / 2.0, [r; 2]);
        }
        self.var += ((r - self.smooth).abs() - self.var) * 0.25;
        self.smooth += (r - self.smooth) * 0.125;
        if now.saturating_sub(self.since) > 10 * SEC {
            (self.since, self.low) = (now, [r, self.low[0]]);
        }
        self.low[0] = self.low[0].min(r);
    }
    pub fn rtt(&self) -> Time {
        if self.smooth == 0.0 { 100 * MS } else { self.smooth as Time }
    }
    pub fn jitter(&self) -> Time {
        self.var as Time
    }
    /// So lange stehen Pakete unterwegs an
    pub fn waiting(&self) -> Time {
        (self.smooth - self.low[0].min(self.low[1])).max(0.0) as Time
    }
    /// Danach gilt ein Paket als verloren. `later`: Ein später verschicktes ist schon bestätigt
    pub fn patience(&self, later: bool) -> Time {
        let r = self.rtt() + (4.0 * self.var) as Time;
        if later { r + 5 * MS } else { r * 2 + 25 * MS }
    }
}
pub struct Pace {
    /// Bytes je Sekunde
    pub rate: f64,
    most: f64,
    tokens: f64,
    last: Time,
    /// Seit der letzten Bewertung
    round: Time,
    sent: f64,
    lost: f64,
    /// Verlust zuletzt, 0 bis 1
    pub loss: f64,
}
impl Pace {
    pub fn new(most: f64, now: Time) -> Self {
        let rate = (most * 0.5).max(FLOOR);
        Self { rate, most: most.max(FLOOR), tokens: 6000.0, last: now, round: now, sent: 0.0, lost: 0.0, loss: 0.0 }
    }
    pub fn set_most(&mut self, most: f64) {
        self.most = most.max(FLOOR);
        self.rate = self.rate.min(self.most);
    }
    pub(super) fn count(&mut self, lost: bool) {
        self.sent += 1.0;
        self.lost += lost as u32 as f64;
    }
    /// Ansparen, höchstens ein Zwanzigstel einer Sekunde
    pub(super) fn refill(&mut self, now: Time) {
        let dt = now.saturating_sub(self.last) as f64 / SEC as f64;
        self.last = now;
        self.tokens = (self.tokens + self.rate * dt).min((self.rate * 0.05).max(4000.0));
    }
    pub(super) fn may(&self) -> bool {
        self.tokens > 0.0
    }
    pub(super) fn spend(&mut self, bytes: usize) {
        self.tokens -= bytes as f64;
    }
    /// Alle 200 ms, sobald genug Pakete ihr Schicksal kennen
    pub(super) fn judge(&mut self, waiting: Time, now: Time) {
        if now.saturating_sub(self.round) < 200 * MS || self.sent < 8.0 {
            return;
        }
        let loss = self.lost / self.sent;
        self.loss += (loss - self.loss) * 0.3;
        (self.sent, self.lost, self.round) = (0.0, 0.0, now);
        self.rate = if waiting > QUEUE {
            self.rate * 0.8
        } else if self.loss > 0.1 {
            self.rate * (1.0 - 0.5 * self.loss)
        } else if self.loss < 0.06 {
            self.rate * 1.06 + 500.0
        } else {
            self.rate
        }
        .clamp(FLOOR, self.most);
    }
}
