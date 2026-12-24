//! Die Straße trocknet dort zuerst, wo gefahren wird: Eine Karte in den Metern der Strecke merkt sich, wie viel vom
//! Wasser die Reifen schon verdrängt haben. Regen füllt sie wieder auf.

/// Zelle quer in Metern
pub const ACROSS: f32 = 0.25;
/// Zelle längs in Metern. Eine sehr lange Strecke bekommt längere
const ALONG: f32 = 2.0;
const MOST: f32 = 8192.0;
/// So viel vom Rest nimmt ein Reifen mit, der einmal darüber rollt
const ONCE: f32 = 0.032;
/// Daneben drückt er das Wasser nur beiseite, m
const EDGE: f32 = 0.12;

#[derive(Clone, Debug)]
pub struct Damp {
    dry: Vec<f32>,
    pub wide: usize,
    pub high: usize,
    /// Meter je Zelle längs, eine ganze Zahl
    pub step: f32,
    len: f32,
    half: f32,
}
impl Damp {
    pub fn new(len: f32, half: f32) -> Self {
        let step = (len / MOST).ceil().max(ALONG);
        let (wide, high) = ((len / step).ceil().max(1.0) as usize, (half * 2.0 / ACROSS).ceil().max(1.0) as usize);
        Self { dry: vec![0.0; wide * high], wide, high, step, len, half: high as f32 * ACROSS * 0.5 }
    }
    /// 0 = so nass wie alles, 1 = trocken gefahren. Außerhalb der Karte ist nichts trocken
    pub fn at(&self, s: f32, t: f32) -> f32 {
        let (x, y) = ((s.rem_euclid(self.len) / self.step) as usize, (t + self.half) / ACROSS);
        if y < 0.0 || y as usize >= self.high { 0.0 } else { self.dry[y as usize * self.wide + x.min(self.wide - 1)] }
    }
    /// Ein Reifen der Breite `width` war um `go` Meter weiter hinten und steht jetzt bei `s`, `t`
    pub fn roll(&mut self, s: f32, t: f32, go: f32, width: f32) {
        let go = go.abs().min(20.0);
        let (from, to) = ((s - go) / self.step, s / self.step);
        let rim = width * 0.5 + EDGE;
        let (low, high) = ((t - rim + self.half) / ACROSS, (t + rim + self.half) / ACROSS);
        for x in from.floor() as i64..=to.floor() as i64 {
            let long = (to.min(x as f32 + 1.0) - from.max(x as f32)).max(0.0);
            let i = x.rem_euclid(self.wide as i64) as usize;
            for y in low.floor().max(0.0) as i64..=high.floor().min(self.high as f32 - 1.0) as i64 {
                let part = (high.min(y as f32 + 1.0) - low.max(y as f32)).clamp(0.0, 1.0);
                let c = &mut self.dry[y as usize * self.wide + i];
                *c += (1.0 - *c) * ONCE * long * part;
            }
        }
    }
    /// Regen: So viel vom Trockenen bleibt
    pub fn rain(&mut self, keep: f32) {
        self.dry.iter_mut().for_each(|c| *c *= keep);
    }
    /// Für das Bild, Zeile für Zeile
    pub fn bytes(&self) -> Vec<u8> {
        self.dry.iter().map(|c| (c * 255.0) as u8).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_dries_and_rain_wets_it_again() {
        let mut d = Damp::new(1000.0, 6.0);
        // Achtzig Autos, je zwei Räder hintereinander, ein Bild ist ein Meter
        for _ in 0..160 {
            for m in 0..=100 {
                d.roll(450.0 + m as f32, 2.0, 1.0, 0.25);
            }
        }
        assert!(d.at(500.0, 2.0) > 0.9 && d.at(500.0, 0.0) == 0.0 && d.at(300.0, 2.0) == 0.0, "{}", d.at(500.0, 2.0));
        assert!(d.at(500.0, 40.0) == 0.0 && d.bytes().len() == d.wide * d.high);
        d.rain(0.5);
        assert!(d.at(500.0, 2.0) < 0.5);
    }
    #[test]
    fn it_does_not_matter_how_long_a_frame_is() {
        let (mut a, mut b) = (Damp::new(300.0, 5.0), Damp::new(300.0, 5.0));
        (0..100).for_each(|m| a.roll(100.0 + m as f32 * 0.5, 0.0, 0.5, 0.3));
        (0..25).for_each(|m| b.roll(101.5 + m as f32 * 2.0, 0.0, 2.0, 0.3));
        assert!((a.at(120.0, 0.0) - b.at(120.0, 0.0)).abs() < 0.002);
        // Über die Startlinie
        a.roll(0.5, 0.0, 2.0, 0.3);
        assert!(a.at(299.5, 0.0) > 0.0);
    }
}
