//! Bildtakt: Grenzen einhalten, ohne zu zittern, und den Schritt der Spielzeit glätten.
use std::time::{Duration, Instant};

pub struct Pace {
    last: Instant,
    /// Wann das nächste Bild frühestens beginnt
    due: Instant,
    dts: [f32; 4],
}
impl Default for Pace {
    fn default() -> Self {
        let now = Instant::now();
        Self { last: now, due: now, dts: [1.0 / 60.0; 4] }
    }
}
impl Pace {
    pub fn reset(&mut self) {
        (self.last, self.due) = (Instant::now(), Instant::now());
    }
    /// Auf den nächsten Zeitpunkt warten, `least`: kürzester Abstand (s).
    /// Rückgabe: echter Bildabstand (ms) und geglätteter Schritt (s).
    pub fn wait(&mut self, least: f32) -> (f32, f32) {
        if least > 0.0 {
            // Vom Soll aus weiterzählen: Ein Bild, das eine Spur zu spät war, verschiebt nicht alle folgenden
            let step = Duration::from_secs_f32(least);
            let now = Instant::now();
            self.due = (self.due + step).max(now.checked_sub(step / 2).unwrap_or(now)).min(now + step);
            // Das Betriebssystem weckt auf etwa eine halbe Millisekunde genau, den Rest zählt die CPU ab
            if let Some(rest) = self.due.checked_duration_since(now + Duration::from_micros(900)) {
                std::thread::sleep(rest);
            }
            while Instant::now() < self.due {
                std::hint::spin_loop();
            }
        } else {
            self.due = Instant::now();
        }
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        // Vier Bilder mitteln: gleichmäßige Schritte statt Zittern durch das Betriebssystem
        self.dts.rotate_left(1);
        self.dts[3] = dt.clamp(1.0 / 500.0, 1.0 / 20.0);
        (dt * 1000.0, self.dts.iter().sum::<f32>() / 4.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limit_is_kept_on_average() {
        let mut p = Pace::default();
        p.wait(0.005);
        let t = Instant::now();
        for _ in 0..40 {
            p.wait(0.005);
        }
        let s = t.elapsed().as_secs_f32();
        // Nach oben großzügig: auf einem vollen Rechner darf es länger dauern
        assert!((0.18..2.0).contains(&s), "{s}");
    }
}
