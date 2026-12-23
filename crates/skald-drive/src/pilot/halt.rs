//! Halt an der Box: abbiegen, vor dem eigenen Stand stehen, wieder hinaus. Und der Halt nach dem Ziel einer Etappe.
use super::Pilot;
use crate::track::{Pit, Road};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    pub stand: u32,
    /// Unterwegs dorthin. Wer sich zu spät entscheidet, kommt erst in der nächsten Runde
    pub on: bool,
    /// Steht vor dem Stand
    pub there: bool,
    /// Bedient, er darf wieder hinaus
    pub go: bool,
}

/// Womit er hinter dem Ziel einer Etappe ausrollt, m/s²
const OUT: f32 = 5.0;
impl Road {
    /// Höchsttempo hinter dem Ziel einer Etappe: Am Ende der Straße steht er. `nose`: halbe Länge des Autos
    pub(super) fn run_out(&self, s: f32, nose: f32) -> Option<f32> {
        let out = !self.desc.closed && self.from_start(s) > self.goal();
        out.then(|| (2.0 * OUT * (self.len - s - nose - 2.0).max(0.0)).sqrt())
    }
    /// Ist diese Stelle schon hinter dem Ende der Straße?
    pub(super) fn beyond(&self, p: Vec3) -> bool {
        let e = self.at(self.len);
        let d = Vec2::new(p.x - e.p.x, p.z - e.p.z);
        !self.desc.closed && d.dot(e.t) > 0.0 && d.length() < 300.0
    }
}
impl Pilot {
    /// Weiß auch, wo er gerade ist. Zurück kommt die Gasse, solange sie ihn etwas angeht
    pub(super) fn halt(&mut self, r: &Road, s: f32, v: f32) -> Option<(Pit, Stop)> {
        let (p, mut stop) = (r.pit()?, self.stop?);
        let x = p.along(r, s);
        if !stop.on {
            if p.missed(x) {
                return None;
            }
            stop.on = true;
        } else if stop.go && p.past(x) {
            self.stop = None;
            return None;
        }
        stop.there = !stop.go && (p.stand(stop.stand) - x).abs() < 3.2 && v.abs() < 0.5;
        self.stop = Some(stop);
        Some((p, stop))
    }
}
