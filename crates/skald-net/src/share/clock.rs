//! Welchen Augenblick des Servers der Mitspieler gerade zeigt: so spät wie nötig, damit der nächste Stand schon da ist,
//! und immer gleichmäßig.
use crate::line::{MS, SEC, Time};

pub struct Clock {
    /// Schritte je Sekunde
    rate: f64,
    /// Abstand zweier Stände in Mikrosekunden
    gap: f64,
    /// Vom Spiel verlangt, 0 = selbst wählen
    pub fixed: Time,
    /// Uhr des Servers minus eigene, geglättet, und wie sehr sie schwankt
    ahead: Option<f64>,
    wild: f64,
    shown: f64,
    last: Time,
    pub delay: f64,
}
impl Clock {
    pub fn new(rate: f64, send: f64) -> Self {
        let gap = SEC as f64 / send;
        Self { rate, gap, fixed: 0, ahead: None, wild: 0.0, shown: 0.0, last: 0, delay: gap * 2.0 }
    }
    /// Ein Stand vom Schritt `tick` ist da
    pub fn hear(&mut self, tick: u32, now: Time) {
        let a = tick as f64 / self.rate * SEC as f64 - now as f64;
        let Some(old) = self.ahead.filter(|o| (a - o).abs() < SEC as f64 * 0.4) else {
            (self.ahead, self.wild) = (Some(a), self.gap * 0.25);
            return;
        };
        self.wild += ((a - old).abs() - self.wild) * 0.06;
        self.ahead = Some(old + (a - old) * 0.04);
    }
    /// Gezeigter Augenblick in Schritten des Servers. `loss`: Anteil verlorener Pakete
    pub fn show(&mut self, now: Time, loss: f64) -> Option<f64> {
        let ahead = self.ahead?;
        // Fehlt auch einmal ein Stand, soll der übernächste schon da sein
        let need = self.gap * if loss > 0.01 { 2.0 } else { 1.25 } + self.wild * 2.5 + 2.0 * MS as f64;
        let want = if self.fixed > 0 { self.fixed as f64 } else { need.min(SEC as f64 * 0.4) };
        self.delay += (want - self.delay) * 0.02;
        let dt = now.saturating_sub(std::mem::replace(&mut self.last, now)) as f64;
        let aim = now as f64 + ahead - self.delay;
        let off = aim - (self.shown + dt);
        self.shown = if off.abs() > SEC as f64 * 0.25 {
            aim
        } else {
            // Höchstens drei Prozent schneller oder langsamer, das sieht niemand
            self.shown + dt + (off * 0.05).clamp(-0.03 * dt, 0.03 * dt)
        };
        Some((self.shown / SEC as f64 * self.rate).max(0.0))
    }
    /// Schätzung, welchen Schritt der Server gerade rechnet
    pub fn server(&self, now: Time, rtt: Time) -> Option<f64> {
        self.ahead.map(|a| (now as f64 + a + rtt as f64 / 2.0) / SEC as f64 * self.rate)
    }
    pub fn reset(&mut self) {
        self.ahead = None;
    }
}
