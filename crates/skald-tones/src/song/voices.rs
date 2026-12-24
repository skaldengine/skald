//! Instrumente. Jedes macht aus Tonhöhe, Dauer und Stärke einen Ton in Stereo.
use crate::{
    buf::{Buf, HZ, hit, hold, sine},
    kit::Kit,
};
use skald_sound::dsp::Shape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Strings,
    Choir,
    Brass,
    Flute,
    Pluck,
    Keys,
    Bell,
    /// Weicher Bass
    Bass,
    /// Knurrender Bass
    Growl,
    /// Kurzer Ton eines Synthesizers
    Blip,
    /// Tiefe Fläche, die sich langsam bewegt
    Drone,
}
/// Sägezähne, leicht verstimmt, über die Breite verteilt. `cut`: Grenze des Tiefpasses als Vielfaches des Tons
fn saws(k: &mut Kit, hz: f32, secs: f32, n: usize, off: f32, cut: impl Fn(f32) -> f32) -> [Buf; 2] {
    let mut o = [k.still(secs), k.still(secs)];
    for i in 0..n {
        let u = if n > 1 { i as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        let hz = hz * (1.0 + off * u + k.rnd(-0.2, 0.2) * off);
        let (rate, at) = (k.rnd(4.4, 5.8), k.rnd(0.0, 1.0));
        // Der Beginn der Welle ist überall ein anderer, sonst pfeift es wie aus einem Rohr
        let way = move |t: f32| hz * (1.0 + 0.0035 * (t * 2.0).min(1.0) * sine((t * rate + at).fract()));
        let mut b = k.rough(secs, hz, way);
        let turn = (at * HZ / hz) as usize;
        let turn = turn.min(b.x.len());
        b.x.rotate_left(turn);
        for (s, o) in o.iter_mut().enumerate() {
            let side = if s == 0 { 1.0 - 0.7 * u } else { 1.0 + 0.7 * u };
            o.x.iter_mut().zip(&b.x).for_each(|(o, x)| *o += x * side / n as f32);
        }
    }
    o.map(|b| b.sweep(Shape::Lowpass, 0.7, |t| hz * cut(t)))
}
fn both(b: Buf) -> [Buf; 2] {
    [b.clone(), b]
}
/// Gezupfte Saite (Karplus und Strong): Rauschen läuft im Kreis und wird dabei weicher
fn string(k: &mut Kit, hz: f32, secs: f32, bright: f32) -> Buf {
    let len = HZ / hz - 0.5;
    let (n, part) = (len as usize, len.fract());
    let mut ring = k.noise((n + 2) as f32 / HZ).low(1200.0 + 9000.0 * bright).x;
    ring.resize(n + 2, 0.0);
    let mut o = k.still(secs);
    // Hohe Saiten verklingen schneller
    let loss = (-6.9 / (hz * (4.2 - (hz / 400.0).min(3.0)))).exp();
    let (mut at, mut last) = (0, 0.0);
    for x in &mut o.x {
        let (a, b) = (ring[at], ring[(at + 1) % (n + 1)]);
        let y = a + (b - a) * (1.0 - part);
        *x = y;
        ring[at] = (0.5 * (y + last)) * loss;
        last = y;
        at = (at + 1) % (n + 1);
    }
    o
}
/// Reine Töne: `[Vielfaches, Stärke, Dauer]`
fn partials(k: &Kit, hz: f32, secs: f32, all: &[[f32; 3]]) -> Buf {
    let mut o = k.still(secs);
    for [n, g, d] in all.iter().copied() {
        if hz * n < HZ * 0.4 {
            o.lay(0.0, g, k.tone(secs, move |_| hz * n).env(move |t| hit(t, 0.003, d)));
        }
    }
    o
}
impl Voice {
    /// So lange klingt er nach dem Loslassen
    fn tail(self) -> f32 {
        match self {
            Self::Strings | Self::Choir | Self::Drone => 0.7,
            Self::Brass => 0.25,
            Self::Flute => 0.18,
            Self::Pluck | Self::Keys => 1.0,
            Self::Bell => 2.0,
            Self::Bass | Self::Growl => 0.12,
            Self::Blip => 0.25,
        }
    }
    /// Links und rechts, höchste Spitze `power`
    pub fn play(self, k: &mut Kit, hz: f32, held: f32, power: f32, hard: f32) -> [Buf; 2] {
        let (secs, tail) = (held + self.tail(), self.tail());
        let gate = move |a: f32| move |t: f32| hold(t, a, tail, secs);
        let open = 0.6 + 0.8 * hard;
        let two = match self {
            Self::Strings => {
                let a = (held * 0.35).min(0.45);
                saws(k, hz, secs, 5, 0.0035, |_| 6.0 * open * (0.6 + 0.4 * power)).map(|b| b.env(gate(a)))
            }
            Self::Choir => {
                let a = (held * 0.35).min(0.5);
                saws(k, hz, secs, 5, 0.005, |_| 12.0).map(|b| {
                    let mut o = b.clone().band(620.0, 2.2);
                    let top = o.top();
                    o.lay(0.0, top * 0.5, b.clone().band(1080.0, 3.0));
                    o.lay(0.0, top * 0.16, b.band(2700.0, 3.0));
                    o.env(gate(a))
                })
            }
            Self::Brass => {
                let blow = move |t: f32| 1.4 + 6.5 * open * power * hit(t, 0.05, 0.5 + held);
                saws(k, hz, secs, 3, 0.0025, blow).map(|b| b.env(gate(0.03)))
            }
            Self::Flute => {
                let way = move |t: f32| hz * (1.0 + 0.005 * (t * 2.5).min(1.0) * (t * 33.0).sin());
                let mut o = k.tone(secs, way);
                o.lay(0.0, 0.25, k.tone(secs, move |t| 2.0 * way(t)));
                o.lay(0.0, 0.08, k.tone(secs, move |t| 3.0 * way(t)));
                o.lay(0.0, 0.10, k.noise(secs).band(hz * 2.0, 1.2));
                both(o.env(gate(0.06)))
            }
            Self::Pluck => {
                let o = string(k, hz, secs, (0.25 + 0.5 * hard) * (0.5 + 0.5 * power));
                both(o.env(gate(0.0005)))
            }
            Self::Keys => {
                let d = 1.6 * (220.0 / hz).powf(0.5).clamp(0.3, 2.0);
                let b = 0.35 + 0.65 * hard;
                let all = [
                    [1.0, 1.0, d],
                    [2.001, 0.55, d * 0.7],
                    [3.004, 0.34 * b, d * 0.5],
                    [4.01, 0.22 * b, d * 0.4],
                    [5.02, 0.13 * b, d * 0.3],
                    [7.05, 0.07 * b, d * 0.2],
                ];
                let mut o = partials(k, hz, secs, &all);
                o.lay(0.0, 0.10, k.slap(1100.0, 0.6, 0.006));
                both(o.env(gate(0.001)))
            }
            Self::Bell => {
                let d = 1.5 * (500.0 / hz).powf(0.4).clamp(0.4, 1.6);
                let all = [[1.0, 1.0, d], [2.0, 0.5, d * 0.7], [2.76, 0.3, d * 0.4], [5.4, 0.2, d * 0.2]];
                both(partials(k, hz, secs, &all).env(gate(0.001)))
            }
            Self::Bass => {
                let mut o = k.tone(secs, move |_| hz);
                o.lay(0.0, 0.5, k.rough(secs, hz, move |_| hz).low(hz * 4.0 * open));
                both(o.env(move |t| gate(0.008)(t) * (0.55 + 0.45 * (-t / 0.35).exp())))
            }
            Self::Growl => {
                let bite = move |t: f32| hz * (2.0 + 9.0 * open * (-t / 0.12).exp());
                let mut o = k.rough(secs, hz, move |_| hz * 1.003);
                o.lay(0.0, 0.8, k.rough(secs, hz, move |_| hz * 0.997));
                let mut o = o.sweep(Shape::Lowpass, 1.4, bite).drive(1.8);
                o.lay(0.0, 0.6, k.tone(secs, move |_| hz));
                both(o.env(gate(0.004)))
            }
            Self::Blip => {
                let d = 0.10 + 0.08 * power;
                saws(k, hz, secs, 2, 0.004, move |t| 1.5 + 11.0 * open * (-t / d).exp())
                    .map(|b| b.env(move |t| gate(0.002)(t) * (-t / (2.2 * d)).exp()))
            }
            Self::Drone => {
                let rate = k.rnd(0.11, 0.23);
                let slow = move |t: f32| 2.6 + 1.7 * open * sine((t * rate).fract());
                saws(k, hz, secs, 4, 0.004, slow).map(|b| b.env(gate((held * 0.3).min(1.5))))
            }
        };
        let top = two[0].top().max(two[1].top()).max(1e-9);
        two.map(|b| b.env(|_| power / top))
    }
}
