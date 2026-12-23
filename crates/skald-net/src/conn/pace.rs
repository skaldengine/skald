//! Laufzeit und Tempo. Die Rate richtet sich wie bei WebRTC (Google Congestion Control) nach Verlust und wachsender
//! Laufzeit: Unter 2 % Verlust geht es aufwärts, über 10 % abwärts. Einzelne verlorene Pakete bremsen nicht, sonst wäre
//! jedes Funknetz unspielbar.
use crate::line::{MS, SEC, Time};

/// Darunter sinkt die Rate nie, Bytes je Sekunde
const FLOOR: f64 = 12_000.0;
/// Steht so viel mehr in den Puffern unterwegs, ist die Leitung voll
const QUEUE: Time = 80 * MS;

/// Länger dauert auf der Erde kein Weg
const SLOWEST: Time = 2 * SEC;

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
        // Wer Bestätigungen zurückhält, soll damit nicht erreichen, dass sich Pakete unbegrenzt ansammeln
        let r = rtt.clamp(1, SLOWEST) as f64;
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
    /// Bytes, die in dieser Zeit ankamen
    came: f64,
    /// Kleinster Verlust im jetzigen und im vorigen Abschnitt von fünf Sekunden: So viel verliert die Leitung immer
    usual: [f64; 2],
    since: Time,
    /// Was zuletzt anstand
    waited: Time,
    /// Verlust zuletzt, 0 bis 1
    pub loss: f64,
}
impl Pace {
    pub fn new(most: f64, now: Time) -> Self {
        let rate = (most * 0.5).max(FLOOR);
        Self {
            rate,
            most: most.max(FLOOR),
            tokens: 6000.0,
            last: now,
            round: now,
            sent: 0.0,
            lost: 0.0,
            came: 0.0,
            usual: [1.0; 2],
            since: now,
            waited: 0,
            loss: 0.0,
        }
    }
    pub fn set_most(&mut self, most: f64) {
        self.most = most.max(FLOOR);
        self.rate = self.rate.min(self.most);
    }
    pub(super) fn count(&mut self, bytes: usize, lost: bool) {
        self.sent += 1.0;
        if lost { self.lost += 1.0 } else { self.came += bytes as f64 }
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
        if now.saturating_sub(self.since) > 5 * SEC {
            (self.since, self.usual) = (now, [1.0, self.usual[0]]);
        }
        self.usual[0] = self.usual[0].min(self.loss);
        // Was die Leitung auch bei wenig Verkehr verliert, wird durch Bremsen nicht besser
        let more = self.loss - self.usual[0].min(self.usual[1]);
        let through = self.came * SEC as f64 / (now - self.round) as f64;
        let falls = waiting + 10 * MS < self.waited;
        (self.sent, self.lost, self.came, self.round, self.waited) = (0.0, 0.0, 0.0, now, waiting);
        self.rate = if waiting > QUEUE {
            // Etwas unter das, was durchkam. Leert sich der Stau schon, reicht das
            if falls { self.rate } else { (through * 0.85).clamp(self.rate * 0.5, self.rate) }
        } else if more > 0.1 {
            self.rate * (1.0 - 0.5 * self.loss)
        } else if more < 0.06 {
            self.rate * 1.06 + 500.0
        } else {
            self.rate
        }
        .clamp(FLOOR, self.most);
    }
}
