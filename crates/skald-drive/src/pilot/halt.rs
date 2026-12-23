//! Halt an der Box: abbiegen, vor dem eigenen Stand stehen, wieder hinaus.
use super::Pilot;
use crate::track::{Pit, Road};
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
