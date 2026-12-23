//! Musik aus Teilen: Wechsel genau auf dem Schlag, Spuren kommen und gehen mit der Spannung.
use super::{
    Back, Feed,
    msg::{Grid, ScoreDesc, Tune},
};
use crate::{BLOCK, RATE};
use rtrb::Producer;

/// So viele Teile klingen höchstens zugleich, der letzte läuft, die anderen klingen aus
const RUNNING: usize = 6;

struct Running {
    part: usize,
    feeds: Vec<Feed>,
    /// Lautstärke jeder Spur
    level: Vec<f32>,
    pos: usize,
    env: f32,
    fade: f32,
    gain: f32,
}
struct Sting {
    feed: Box<Feed>,
    gain: f32,
    wait: Option<usize>,
}
#[derive(Default)]
pub struct Score {
    d: Option<Box<ScoreDesc>>,
    armed: Vec<Option<Vec<Feed>>>,
    run: Vec<Running>,
    want: Option<(usize, Grid, f32)>,
    stings: Vec<Sting>,
    level: f32,
    /// Der letzte Eintrag in `run` ist der Teil, der gerade führt
    leads: bool,
}
/// Lautstärke einer Spur bei dieser Spannung
fn weight(f: [f32; 4], x: f32) -> f32 {
    let up = |a: f32, b: f32| if b <= a { (x >= a) as u8 as f32 } else { ((x - a) / (b - a)).clamp(0.0, 1.0) };
    let k = up(f[0], f[1]) * (1.0 - up(f[2], f[3]));
    (k * std::f32::consts::FRAC_PI_2).sin()
}
impl Score {
    pub fn new() -> Self {
        Self { run: Vec::with_capacity(RUNNING), stings: Vec::with_capacity(8), ..Default::default() }
    }
    pub fn tell(&mut self, t: Tune, back: &mut Producer<Back>) {
        match t {
            Tune::Load(d, fade) => {
                self.leave(fade);
                let n = d.parts.len();
                if let Some(old) = self.d.replace(d) {
                    let _ = back.push(Back::Score(old));
                }
                self.armed.drain(..).flatten().for_each(|f| drop(back.push(Back::Feeds(f))));
                self.armed.resize_with(n, || None);
                self.want = None;
            }
            Tune::Arm(p, f) => {
                if let Some(a) = self.armed.get_mut(p)
                    && let Some(old) = a.replace(f)
                {
                    let _ = back.push(Back::Feeds(old));
                }
            }
            Tune::Go(p, at, fade) => self.want = Some((p, at, fade)),
            Tune::Level(x) => self.level = x,
            Tune::Sting(feed, at, gain) => {
                let wait = self.leads.then(|| self.until(at)).flatten().or(Some(0));
                if self.stings.len() < 8 {
                    self.stings.push(Sting { feed, gain, wait });
                } else {
                    let _ = back.push(Back::Feed(feed));
                }
            }
            Tune::Stop(fade) => {
                self.leave(fade);
                self.want = None;
            }
        }
    }
    fn leave(&mut self, fade: f32) {
        for r in &mut self.run {
            r.fade = r.fade.min(-1.0 / (fade.max(0.005) * RATE as f32));
        }
        self.leads = false;
    }
    /// Länge eines Takts in Abtastungen
    fn bar(d: &ScoreDesc) -> f64 {
        60.0 / d.bpm.max(1.0) * d.beats.max(1) as f64 * RATE as f64
    }
    fn len(d: &ScoreDesc, part: usize) -> usize {
        (Self::bar(d) * d.parts[part].bars.max(1) as f64).round() as usize
    }
    /// Abtastungen bis zum nächsten passenden Zeitpunkt
    fn until(&self, at: Grid) -> Option<usize> {
        let (d, r) = (self.d.as_ref()?, self.run.last()?);
        let len = Self::len(d, r.part);
        let step = match at {
            Grid::Now => return Some(0),
            Grid::Beat => Self::bar(d) / d.beats.max(1) as f64,
            Grid::Bar => Self::bar(d),
            Grid::End => len as f64,
        };
        let next = ((r.pos as f64 - 0.5) / step).ceil() * step;
        Some((next.round() as usize).min(len).saturating_sub(r.pos))
    }
    /// Wo die Musik steht: Teil, Takt, Schlag
    pub fn place(&self) -> Option<(usize, u32, u32)> {
        let (d, r) = (self.d.as_ref()?, self.run.last().filter(|_| self.leads)?);
        let beat = (r.pos as f64 / Self::bar(d) * d.beats as f64) as u32;
        Some((r.part, beat / d.beats, beat % d.beats))
    }
    /// Addiert `n` Abtastungen auf links und rechts
    pub fn run(&mut self, n: usize, out: &mut [[f32; BLOCK]], back: &mut Producer<Back>, missed: &mut u32) {
        let mut from = 0;
        while from < n {
            let to = n.min(from + self.next(back).unwrap_or(n).max(1));
            self.play(from, to, out, back, missed);
            from = to;
        }
        self.sting(n, out, back, missed);
    }
    /// Teile wechseln, die jetzt dran sind. Rückgabe: so lange bleibt es dabei
    fn next(&mut self, back: &mut Producer<Back>) -> Option<usize> {
        let d = self.d.as_ref()?;
        if let Some((p, at, fade)) = self.want {
            let wait = if self.leads { self.until(at)? } else { 0 };
            if wait > 0 {
                return Some(wait);
            }
            // Noch nicht bereit: beim nächsten Schlag wieder versuchen
            if self.ready(p) {
                self.leave(fade);
                self.want = None;
                self.begin(p, back);
            }
            return Some(BLOCK);
        }
        if !self.leads {
            return None;
        }
        let r = self.run.last()?;
        let (len, next) = (Self::len(d, r.part), d.parts[r.part].next);
        if r.pos < len {
            return Some(len - r.pos);
        }
        if self.ready(next) {
            self.begin(next, back);
        }
        Some(BLOCK)
    }
    fn ready(&mut self, p: usize) -> bool {
        self.armed.get_mut(p).and_then(|a| a.as_mut()).is_some_and(|f| f.iter_mut().all(|f| f.ready()))
    }
    fn begin(&mut self, part: usize, back: &mut Producer<Back>) {
        let (Some(feeds), Some(d)) = (self.armed[part].take(), &self.d) else { return };
        if self.run.len() == RUNNING {
            let old = self.run.remove(0);
            let _ = back.push(Back::Feeds(old.feeds));
        }
        // Lädt das Spiel ein geändertes Stück, bringt ein Teil womöglich mehr Spuren mit, als hier bekannt sind. Die
        // bleiben stumm
        let layers = &d.parts[part].layers;
        let level = |j: usize| layers.get(j).map_or(0.0, |l| weight(l.fade, self.level) * l.gain);
        let level = (0..feeds.len()).map(level).collect();
        self.run.push(Running { part, feeds, level, pos: 0, env: 1.0, fade: 0.0, gain: d.gain });
        self.leads = true;
        let _ = back.push(Back::Used(part));
    }
    fn play(&mut self, a: usize, b: usize, out: &mut [[f32; BLOCK]], back: &mut Producer<Back>, missed: &mut u32) {
        let k = 1.0 - (-((b - a) as f32) / (RATE as f32 * 0.5)).exp();
        let last = self.run.len().wrapping_sub(1);
        let mut i = 0;
        for (nr, r) in self.run.iter_mut().enumerate() {
            let mut any = false;
            let layers = self.d.as_ref().filter(|_| self.leads && nr == last).map(|d| &d.parts[r.part].layers);
            for (j, f) in r.feeds.iter_mut().enumerate() {
                let mut x = [[0.0; 2]; BLOCK];
                any |= f.pull(&mut x[..b - a], missed);
                let from = r.level[j];
                if let Some(l) = layers.and_then(|l| l.get(j)) {
                    r.level[j] += (weight(l.fade, self.level) * l.gain - from) * k;
                }
                let step = (r.level[j] - from) / (b - a) as f32;
                for (i, x) in x[..b - a].iter().enumerate() {
                    let g = (from + step * i as f32) * (r.env + r.fade * i as f32).max(0.0) * r.gain;
                    out[0][a + i] += x[0] * g;
                    out[1][a + i] += x[1] * g;
                }
            }
            r.env = (r.env + r.fade * (b - a) as f32).max(0.0);
            r.pos += b - a;
            if !any && !(self.leads && nr == last) {
                r.env = 0.0;
            }
        }
        while i < self.run.len() {
            if self.run[i].env <= 0.0 {
                let r = self.run.remove(i);
                let _ = back.push(Back::Feeds(r.feeds));
            } else {
                i += 1;
            }
        }
    }
    fn sting(&mut self, n: usize, out: &mut [[f32; BLOCK]], back: &mut Producer<Back>, missed: &mut u32) {
        let mut i = 0;
        while i < self.stings.len() {
            let s = &mut self.stings[i];
            let from = s.wait.unwrap_or(0).min(n);
            s.wait = s.wait.map(|w| w - from).filter(|w| *w > 0);
            let mut go = true;
            if from < n && s.feed.ready() {
                let mut x = [[0.0; 2]; BLOCK];
                go = s.feed.pull(&mut x[..n - from], missed);
                for (k, x) in x[..n - from].iter().enumerate() {
                    out[0][from + k] += x[0] * s.gain;
                    out[1][from + k] += x[1] * s.gain;
                }
            }
            if go {
                i += 1;
            } else {
                let s = self.stings.swap_remove(i);
                let _ = back.push(Back::Feed(s.feed));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        clip::Pcm,
        mixer::msg::{LayerDesc, PartDesc},
    };
    use std::sync::Arc;
    #[test]
    fn a_track_added_while_the_music_plays_stays_silent() {
        let layers = vec![LayerDesc { gain: 1.0, fade: [0.0, 0.0, 2.0, 2.0] }];
        let d = ScoreDesc { bpm: 120.0, beats: 4, gain: 1.0, parts: vec![PartDesc { bars: 1, next: 0, layers }] };
        let feed = |v: i16| {
            let clip = Arc::new(Pcm { channels: 1, data: vec![v; RATE as usize] });
            Feed::Pcm { clip, at: 0, looped: true }
        };
        let (mut back, _rx) = rtrb::RingBuffer::new(8);
        let mut s = Score::new();
        s.tell(Tune::Load(Box::new(d), 0.0), &mut back);
        s.tell(Tune::Arm(0, vec![feed(8000), feed(20000)]), &mut back);
        s.tell(Tune::Go(0, Grid::Now, 0.0), &mut back);
        let (mut out, mut missed) = ([[0.0; BLOCK]; 2], 0);
        s.run(BLOCK, &mut out, &mut back, &mut missed);
        assert!(out[0].iter().all(|x| (x - 8000.0 / 32767.0).abs() < 1e-3), "{:?}", out[0]);
    }
}
