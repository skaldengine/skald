//! Woher ein Klang seine Töne hat: Speicher, gepackte Datei, gerechnet oder von einem Menschen am anderen Ende.
use crate::{
    BLOCK,
    clip::{Pcm, Stream},
    dsp::hermite,
    synth::Synth,
    talk::Live,
};
use std::sync::Arc;

pub enum Feed {
    Pcm { clip: Arc<Pcm>, at: usize, looped: bool },
    Stream(Stream),
    Synth(Box<dyn Synth>),
    Live(Live),
}
impl Feed {
    pub fn ready(&mut self) -> bool {
        match self {
            Self::Stream(s) => s.ready(),
            _ => true,
        }
    }
    /// Zwei Kanäle, die sich unterscheiden?
    pub fn stereo(&self) -> bool {
        match self {
            Self::Pcm { clip, .. } => clip.channels == 2,
            Self::Stream(_) => true,
            Self::Synth(_) | Self::Live(_) => false,
        }
    }
    /// Füllt `out` ganz, notfalls mit Stille. `false`: Der Klang ist zu Ende
    pub fn pull(&mut self, out: &mut [[f32; 2]], missed: &mut u32) -> bool {
        match self {
            Self::Pcm { clip, at, looped } => {
                let (c, n) = (clip.channels, clip.data.len() / clip.channels);
                for o in out.iter_mut() {
                    if *at >= n {
                        if !*looped || n == 0 {
                            *o = [0.0; 2];
                            continue;
                        }
                        *at = 0;
                    }
                    let k = *at * c;
                    *o = [clip.data[k] as f32 / 32767.0, clip.data[k + c - 1] as f32 / 32767.0];
                    *at += 1;
                }
                *looped || *at < n
            }
            Self::Stream(s) => {
                let (n, more) = s.take(out);
                out[n..].fill([0.0; 2]);
                *missed += (more && n < out.len()) as u32;
                more
            }
            Self::Synth(s) => s.fill(out),
            Self::Live(l) => l.pull(out),
        }
    }
}
/// Schnellste Wiedergabe
pub const FASTEST: f32 = 4.0;

/// Spielt eine Quelle schneller oder langsamer ab
#[derive(Default)]
pub struct Vary {
    hist: [[f32; 2]; 4],
    t: f32,
    used: bool,
}
impl Vary {
    /// Das Tempo wandert im Block von `a` nach `b`
    pub fn pull(&mut self, f: &mut Feed, out: &mut [[f32; 2]], a: f32, b: f32, missed: &mut u32) -> bool {
        let n = out.len();
        if !self.used && (a - 1.0).abs() < 1e-5 && (b - 1.0).abs() < 1e-5 {
            let go = f.pull(out, missed);
            for (h, o) in self.hist.iter_mut().rev().zip(out.iter().rev()) {
                *h = *o;
            }
            return go;
        }
        self.used = true;
        let (a, b) = (a.clamp(0.05, FASTEST), b.clamp(0.05, FASTEST));
        let step = |i: usize| a + (b - a) * (i + 1) as f32 / n as f32;
        // Erst zählen, wie viel gebraucht wird, dann genau das holen
        let mut t = self.t;
        let need: usize = (0..n)
            .map(|i| {
                t += step(i);
                let k = t as usize;
                t -= k as f32;
                k
            })
            .sum();
        let mut raw = [[0.0; 2]; BLOCK * FASTEST as usize + 4];
        let go = f.pull(&mut raw[..need], missed);
        let mut next = raw.iter();
        for (i, o) in out.iter_mut().enumerate() {
            self.t += step(i);
            while self.t >= 1.0 {
                self.t -= 1.0;
                self.hist.rotate_left(1);
                self.hist[3] = *next.next().unwrap_or(&[0.0; 2]);
            }
            let h = &self.hist;
            *o = [0, 1].map(|c| hermite([h[0][c], h[1][c], h[2][c], h[3][c]], self.t));
        }
        go
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_speed_is_an_octave_higher() {
        let data = (0..48000).map(|i| ((i as f32 * 0.05).sin() * 20000.0) as i16).collect();
        let mut f = Feed::Pcm { clip: Arc::new(Pcm { channels: 1, data }), at: 0, looped: false };
        let (mut v, mut m, mut all) = (Vary::default(), 0, vec![]);
        for _ in 0..80 {
            let mut o = [[0.0; 2]; 200];
            v.pull(&mut f, &mut o, 2.0, 2.0, &mut m);
            all.extend(o.map(|o| o[0]));
        }
        let cross = all.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32;
        assert!((cross - 16000.0 * 0.1 / std::f32::consts::TAU).abs() < 3.0, "{cross}");
    }
}
