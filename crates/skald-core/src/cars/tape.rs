//! Das Band: Wo alle Autos in den letzten Minuten waren, zum Ansehen nach dem Rennen. Es schreibt nur mit, wenn ein
//! Skript darum bittet. Beim Zeigen fährt niemand, danach steht alles wieder dort, wo es vorher war.
use super::{Garage, Vehicle};
use skald_drive::car::Shot;
use std::collections::{BTreeMap, VecDeque};

/// Sekunden zwischen zwei Bildern auf dem Band
const STEP: f64 = 1.0 / 30.0;
/// Liegt mehr dazwischen, stand das Band: Solange es läuft, schreibt niemand mit
const HOLE: f64 = 0.5;

pub struct Tape {
    /// So viele Sekunden behält es
    keep: f32,
    frames: VecDeque<Frame>,
    /// Zeit auf dem Band, die gerade zu sehen ist
    at: Option<f64>,
    shown: f64,
    /// Autos, wie sie waren, bevor das Band lief
    before: BTreeMap<u32, Vehicle>,
}
struct Frame {
    time: f64,
    cars: Box<[(u32, Shot)]>,
}
impl Frame {
    fn of(&self, id: u32) -> Option<&Shot> {
        self.cars.binary_search_by_key(&id, |c| c.0).ok().map(|i| &self.cars[i].1)
    }
}
impl Garage {
    /// Ab jetzt mitschreiben, oder mit 0 damit aufhören. Ein altes Band ist damit gelöscht
    pub fn record(&mut self, keep: f32) {
        self.unplay();
        let tape = Tape { keep, frames: VecDeque::new(), at: None, shown: 0.0, before: BTreeMap::new() };
        self.tape = (keep > 0.0).then(|| Box::new(tape));
    }
    /// Anfang und Ende des Bands
    pub fn recorded(&self) -> Option<(f64, f64)> {
        let f = &self.tape.as_ref()?.frames;
        (f.len() > 1).then(|| (f[0].time, f[f.len() - 1].time))
    }
    pub fn plays(&self) -> bool {
        self.tape.as_ref().is_some_and(|t| t.at.is_some())
    }
    /// Diese Zeit zeigen. Zurück kommt die, die wirklich zu sehen ist: Lücken überspringt es, vorwärts wie rückwärts.
    /// `None`: Es gibt noch kein Band
    pub fn play(&mut self, at: f64) -> Option<f64> {
        let (from, to) = self.recorded()?;
        let t = self.tape.as_mut()?;
        let mut at = at.clamp(from, to);
        let i = t.frames.partition_point(|f| f.time <= at).clamp(1, t.frames.len() - 1);
        let (a, b) = (t.frames[i - 1].time, t.frames[i].time);
        if b - a > HOLE && at > a && at < b {
            at = if t.at.is_some_and(|was| was >= b) { a } else { b };
        }
        if t.at.replace(at).is_none() {
            (t.before, t.shown) = (self.cars.clone(), at);
            self.cars.values_mut().for_each(|v| v.led = true);
        }
        Some(at)
    }
    /// Das Band anhalten und alle Autos zurückstellen. Zurück kommen die, deren Ding noch umgestellt werden muss
    pub fn unplay(&mut self) -> Vec<u32> {
        let Some(t) = self.tape.as_mut().filter(|t| t.at.is_some()) else { return vec![] };
        t.at = None;
        let mut out = vec![];
        for (id, old) in std::mem::take(&mut t.before) {
            if let Some(v) = self.cars.get_mut(&id) {
                // Klang und Scheibenwischer laufen weiter, nur gefahren wird wieder von dort
                (v.car, v.led, v.held, v.driver, v.place) = (old.car, old.led, old.held, old.driver, old.place);
                v.lap.moved();
                out.push(id);
            }
        }
        out
    }
    /// Ein Bild dazu, höchstens alle `STEP` Sekunden
    pub(super) fn write(&mut self, now: f64) {
        let Some(t) = self.tape.as_mut().filter(|t| t.at.is_none()) else { return };
        // Ein Netzspiel rechnet die letzten Bilder manchmal noch einmal: Dann gilt das neue
        while t.frames.back().is_some_and(|f| f.time >= now) {
            t.frames.pop_back();
        }
        if t.frames.back().is_some_and(|f| now - f.time < STEP * 0.9) {
            return;
        }
        let cars = self.cars.iter().map(|(id, v)| (*id, Shot::of(&v.car))).collect();
        t.frames.push_back(Frame { time: now, cars });
        while t.frames.front().is_some_and(|f| f.time < now - f64::from(t.keep)) {
            t.frames.pop_front();
        }
    }
    /// Autos so hinstellen, wie das Band es zeigt
    pub(super) fn playback(&mut self) {
        let Some(t) = &mut self.tape else { return };
        let (Some(at), true) = (t.at, t.frames.len() > 1) else { return };
        let dt = (at - std::mem::replace(&mut t.shown, at)) as f32;
        let i = t.frames.partition_point(|f| f.time <= at).clamp(1, t.frames.len() - 1);
        let (a, b) = (&t.frames[i - 1], &t.frames[i]);
        let gap = ((b.time - a.time) as f32).max(1e-3);
        let x = ((at - a.time) as f32 / gap).clamp(0.0, 1.0);
        for (id, v) in &mut self.cars {
            // Wen es damals noch nicht gab, der bleibt, wo er ist
            let Some(p) = a.of(*id).or_else(|| b.of(*id)) else { continue };
            v.car.act(p, b.of(*id).unwrap_or(p), x, gap, dt);
        }
    }
}
