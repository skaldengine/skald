//! Ein Klang im Mischer: Quelle, Tonhöhe, Dämpfung, Richtung, Echos.
use super::{
    bus::Bus,
    feed::{Feed, Vary},
    msg::{ECHOES, Params},
    speakers::{CHANNELS, Speakers},
};
use crate::{
    BLOCK, RATE,
    dsp::{Bands, Binaural, Delay},
};

/// Längstes Echo in Abtastungen (1,3 s, eine Wand in 220 m)
pub const LONGEST: usize = 62000;

/// Was alle Klänge gemeinsam benutzen
pub(super) struct Desk<'a> {
    pub buses: &'a mut [Bus],
    /// Echos und Hall aus acht Richtungen
    pub bed: &'a mut [[f32; BLOCK]; 8],
    pub corners: &'a [glam::Vec3; 8],
    pub lines: &'a mut Vec<Box<Delay>>,
    pub speakers: Speakers,
    pub missed: u32,
}
pub struct Voice {
    pub id: u32,
    pub bus: usize,
    /// Hat einen Ort. Sonst kommt er so aus den Lautsprechern, wie er aufgenommen ist
    pub placed: bool,
    feed: Feed,
    vary: Vary,
    now: Params,
    goal: Params,
    bands: Bands,
    wet: Bands,
    dull: [f32; ECHOES],
    head: Box<Binaural>,
    was_fine: bool,
    pan: [f32; CHANNELS],
    env: f32,
    /// Änderung von `env` je Abtastung
    fade: f32,
    leaving: bool,
    /// Beginnt nach so vielen Abtastungen
    wait: usize,
    line: Option<Box<Delay>>,
    wants_line: bool,
    tail: Option<usize>,
    fresh: bool,
}
impl Voice {
    /// `wait` und `fade` in Sekunden. `echo`: braucht einzelne Echos
    pub fn new(id: u32, bus: usize, feed: Feed, placed: bool, p: Params, wait: f32, fade: f32, echo: bool) -> Self {
        let p = if p.whole() { p } else { Params { gain: 0.0, ..Default::default() } };
        Self {
            id,
            bus,
            placed,
            feed,
            vary: Vary::default(),
            now: p,
            goal: p,
            bands: Bands::default(),
            wet: Bands::default(),
            dull: [0.0; ECHOES],
            head: Box::default(),
            was_fine: p.fine,
            pan: [0.0; CHANNELS],
            env: if fade > 0.0 { 0.0 } else { 1.0 },
            fade: if fade > 0.0 { 1.0 / (fade * RATE as f32) } else { 0.0 },
            leaving: false,
            wait: (wait.max(0.0) * RATE as f32) as usize,
            line: None,
            wants_line: echo && placed,
            tail: None,
            fresh: true,
        }
    }
    pub fn set(&mut self, p: Params) {
        if p.whole() {
            self.goal = p;
        }
    }
    pub fn shape(&mut self, v: [f32; 4]) {
        if let Feed::Synth(s) = &mut self.feed {
            s.set(v);
        }
    }
    pub fn stop(&mut self, secs: f32) {
        (self.leaving, self.fade) = (true, -1.0 / (secs.max(0.004) * RATE as f32));
        // Noch nicht begonnen: gar nicht erst anfangen
        if self.wait > 0 {
            (self.env, self.wait) = (0.0, 0);
        }
    }
    /// Ein Stück weiter. `false`: fertig
    pub(super) fn run(&mut self, n: usize, d: &mut Desk) -> bool {
        let mut from = 0;
        if self.wait > 0 {
            from = self.wait.min(n);
            self.wait -= from;
            if from == n {
                return true;
            }
        }
        if self.fresh && self.tail.is_none() {
            if !self.feed.ready() {
                return !self.leaving;
            }
            if self.wants_line {
                self.line = d.lines.pop();
            }
            (self.fresh, self.pan) = (false, d.speakers.pan(self.now.dir, self.now.spread));
        }
        let mut x = [[0.0; 2]; BLOCK];
        let k = 1.0 - (-(n as f32) / (RATE as f32 * 0.014)).exp();
        let old = self.now;
        self.now.approach(&self.goal, k);
        if self.tail.is_none() {
            let go = self.vary.pull(&mut self.feed, &mut x[from..n], old.pitch, self.now.pitch, &mut d.missed);
            // Auch aus einer kaputten Datei oder einem Motor ohne Drehzahl darf nur Zahlen kommen
            if !x[from..n].iter().map(|x| x[0] + x[1]).sum::<f32>().is_finite() {
                x = [[0.0; 2]; BLOCK];
            }
            self.swell(&mut x[from..n]);
            if !go || (self.leaving && self.env <= 0.0) {
                // Zu Ende sein kann er erst am Ende dieses Blocks. Danach klingen noch die Filter der Ohren
                self.tail = Some(n + self.longest() + 160);
            }
        }
        if self.placed {
            self.place(&x[..n], &old, d)
        } else {
            self.flat(&x[..n], old.gain, d)
        }
        if let Some(t) = &mut self.tail {
            *t = t.saturating_sub(n);
            if *t == 0 {
                d.lines.extend(self.line.take().map(|mut l| {
                    l.clear();
                    l
                }));
                return false;
            }
        }
        true
    }
    fn longest(&self) -> usize {
        let far = self.now.taps.iter().filter(|t| t.gain > 1e-4).map(|t| t.delay as usize).max();
        if self.line.is_some() { far.unwrap_or(0) } else { 0 }
    }
    fn swell(&mut self, x: &mut [[f32; 2]]) {
        if self.fade == 0.0 {
            return;
        }
        for x in x {
            self.env = (self.env + self.fade).clamp(0.0, 1.0);
            // Unten sanfter: So klingt eine Blende gleichmäßig
            let g = self.env * (2.0 - self.env) * 0.5 + self.env * 0.5;
            *x = x.map(|x| x * g);
        }
        if self.env >= 1.0 && !self.leaving {
            self.fade = 0.0;
        }
    }
    fn flat(&mut self, x: &[[f32; 2]], from: f32, d: &mut Desk) {
        let (b, step) = (&mut d.buses[self.bus], (self.now.gain - from) / x.len() as f32);
        for (i, x) in x.iter().enumerate() {
            let g = from + step * (i + 1) as f32;
            b.buf[0][i] += x[0] * g;
            b.buf[1][i] += x[1] * g;
        }
    }
    fn place(&mut self, x: &[[f32; 2]], old: &Params, d: &mut Desk) {
        let n = x.len();
        let (mut raw, stereo) = ([0.0; BLOCK], self.feed.stereo());
        for (m, x) in raw.iter_mut().zip(x) {
            *m = if stereo { (x[0] + x[1]) * 0.5 } else { x[0] };
        }
        let mut wet = raw;
        if self.now.send != [0.0; 3] || old.send != [0.0; 3] {
            self.wet.run(&mut wet[..n], self.now.send);
            d.buses[self.bus].send.iter_mut().zip(&wet[..n]).for_each(|(s, w)| *s += w);
        }
        let mut dry = raw;
        self.bands.run(&mut dry[..n], self.now.bands.map(|b| b * self.now.gain));
        self.direct(&dry[..n], d);
        self.echo(&raw[..n], old, d);
    }
    fn direct(&mut self, m: &[f32], d: &mut Desk) {
        let n = m.len();
        let ears = d.speakers == Speakers::Headphones;
        let fine = ears && self.now.fine;
        let out = &mut d.buses[self.bus].buf;
        let goal = d.speakers.pan(self.now.dir, self.now.spread);
        // Beim Wechsel zwischen beiden Verfahren einen Block lang überblenden
        let (a, b) = match (self.was_fine, fine) {
            (true, true) => (1.0, 1.0),
            (false, true) => (0.0, 1.0),
            (true, false) if ears => (1.0, 0.0),
            _ => (0.0, 0.0),
        };
        self.was_fine = fine;
        if a > 0.0 || b > 0.0 {
            let keep = 1.0 - self.now.spread * 0.85;
            let mut x = [0.0; BLOCK];
            for i in 0..n {
                x[i] = m[i] * (a + (b - a) * (i + 1) as f32 / n as f32) * keep;
            }
            let (l, r) = out.split_at_mut(1);
            self.head.run(&x[..n], self.now.dir, [&mut l[0][..n], &mut r[0][..n]]);
            let around = (1.0 - keep * keep).sqrt() * 0.707;
            for i in 0..n {
                let s = m[i] * around * b;
                l[0][i] += s;
                r[0][i] += s;
            }
        }
        if a < 1.0 || b < 1.0 {
            for (c, out) in out.iter_mut().enumerate().take(d.speakers.channels()) {
                let (p, q) = (self.pan[c] * (1.0 - a), goal[c] * (1.0 - b));
                if p != 0.0 || q != 0.0 {
                    let step = (q - p) / n as f32;
                    m.iter().zip(out).enumerate().for_each(|(i, (m, o))| *o += m * (p + step * (i + 1) as f32));
                }
            }
        }
        self.pan = goal;
    }
    /// Einzelne Echos von Wänden, verteilt auf die acht Richtungen
    fn echo(&mut self, m: &[f32], old: &Params, d: &mut Desk) {
        let Some(line) = &mut self.line else { return };
        let n = m.len();
        let level = d.buses[self.bus].chain;
        m.iter().for_each(|m| line.push(*m));
        for k in 0..ECHOES {
            let (a, b) = (old.taps[k], self.now.taps[k]);
            if a.gain < 1e-5 && b.gain < 1e-5 {
                continue;
            }
            let w = corners(b.dir, d.corners);
            let mut y = [0.0; BLOCK];
            for (i, y) in y[..n].iter_mut().enumerate() {
                let t = (i + 1) as f32 / n as f32;
                let at = (a.delay + (b.delay - a.delay) * t).clamp(1.0, line.max() as f32 - 300.0);
                let x = line.between(at + (n - 1 - i) as f32) * (a.gain + (b.gain - a.gain) * t) * level;
                self.dull[k] += (x - self.dull[k]) * b.clear;
                *y = self.dull[k];
            }
            for (bed, w) in d.bed.iter_mut().zip(w).filter(|w| w.1 > 0.0) {
                bed.iter_mut().zip(&y[..n]).for_each(|(o, y)| *o += y * w);
            }
        }
    }
}
/// Anteile der acht Ecken für eine Richtung, Energie 1
pub fn corners(dir: glam::Vec3, c: &[glam::Vec3; 8]) -> [f32; 8] {
    let w = c.map(|c| c.dot(dir).max(0.0).powi(3));
    let e = w.iter().map(|w| w * w).sum::<f32>().sqrt().max(1e-6);
    w.map(|w| w / e)
}
impl Params {
    fn approach(&mut self, g: &Params, k: f32) {
        let go = |a: &mut f32, b: f32| *a += (b - *a) * k;
        go(&mut self.gain, g.gain);
        go(&mut self.pitch, g.pitch);
        go(&mut self.spread, g.spread);
        (0..3).for_each(|i| go(&mut self.bands[i], g.bands[i]));
        (0..3).for_each(|i| go(&mut self.send[i], g.send[i]));
        self.dir = self.dir.lerp(g.dir, k * 1.5).normalize_or(g.dir);
        self.fine = g.fine;
        for (a, b) in self.taps.iter_mut().zip(&g.taps) {
            // Springt eine Wand, wird ihr Echo leise, zieht um und wird wieder laut
            let jump = (a.delay - b.delay).abs() > 400.0;
            if jump && a.gain > 1e-3 {
                a.gain *= 0.5;
                continue;
            }
            if jump {
                (a.delay, a.dir) = (b.delay, b.dir);
            }
            go(&mut a.delay, b.delay);
            go(&mut a.gain, b.gain);
            a.clear = b.clear;
            a.dir = a.dir.lerp(b.dir, k).normalize_or(b.dir);
        }
    }
}
