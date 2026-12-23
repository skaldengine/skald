//! Der Mischer: nimmt Aufträge an und rechnet Block für Block, was zu hören ist. Er belegt dabei keinen Speicher
//! und wartet auf niemanden, denn er läuft auf dem Thread des Ausgabegeräts.
mod bus;
mod feed;
mod msg;
mod score;
mod space;
mod speakers;
mod voice;

pub use crate::dsp::Squeeze;
pub use feed::Feed;
pub use msg::*;
pub use speakers::{CHANNELS, Speakers};
pub use voice::Voice;

use crate::{
    BLOCK, RATE,
    dsp::{Limiter, Loudness},
};
use bus::Bus;
use rtrb::{Consumer, Producer};
use score::Score;
use space::Space;
use voice::Desk;

/// Mehr Klänge rechnet er nie zugleich
const MOST: usize = 160;

/// Was gerade zu hören ist
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Je Bus: Pegel und Spitze in dB, Kompressor und Ausweichen in dB
    pub buses: Vec<[f32; 4]>,
    /// Letzte 0,4 s, letzte 3 s, seit Beginn (LUFS)
    pub loudness: [f32; 3],
    pub peak: f32,
    /// Wie stark der Begrenzer eingreift, in dB
    pub limited: f32,
    pub voices: usize,
    pub halls: usize,
    /// Teil, Takt und Schlag der Musik
    pub music: Option<(usize, u32, u32)>,
    /// So oft kam eine gepackte Datei nicht nach
    pub missed: u32,
    /// Rechenzeit im Verhältnis zur Spieldauer
    pub load: f32,
    /// Gerechnete Sekunden
    pub time: f64,
}
pub struct Mixer {
    rx: Consumer<Msg>,
    back: Producer<Back>,
    voices: Vec<Box<Voice>>,
    buses: Vec<Bus>,
    levels: Vec<f32>,
    space: Space,
    score: Score,
    /// Bus der Musik
    music: usize,
    speakers: Speakers,
    limiter: Limiter,
    top: f32,
    aim: Option<f32>,
    rider: f32,
    loudness: Loudness,
    volume: [f32; 3],
    missed: u32,
    count: u64,
}
impl Mixer {
    pub fn new(speakers: Speakers, rx: Consumer<Msg>, back: Producer<Back>) -> Self {
        let bus = |n: &str| Bus::new(BusDesc { name: n.into(), gain: 1.0, ..Default::default() });
        Self {
            rx,
            back,
            voices: Vec::with_capacity(MOST),
            buses: vec![bus("master"), bus("space")],
            levels: vec![-120.0; 64],
            space: Space::new(),
            score: Score::new(),
            music: 0,
            speakers,
            limiter: Limiter::new(CHANNELS),
            top: 0.89,
            aim: None,
            rider: 1.0,
            loudness: Loudness::new(CHANNELS),
            volume: [1.0, 1.0, 0.0],
            missed: 0,
            count: 0,
        }
    }
    pub fn speakers(&self) -> Speakers {
        self.speakers
    }
    pub fn set_speakers(&mut self, s: Speakers) {
        self.speakers = s;
    }
    /// Füllt `out`, die Kanäle abwechselnd, `channels` je Abtastung
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        for part in out.chunks_mut(BLOCK * channels) {
            self.listen();
            let n = part.len() / channels;
            self.block(n);
            let (b, own) = (&self.buses[MASTER].buf, self.speakers.channels());
            for (i, frame) in part.chunks_mut(channels).enumerate() {
                for (c, x) in frame.iter_mut().enumerate() {
                    *x = if channels == 1 {
                        (b[0][i] + b[1][i]) * 0.5
                    } else if c < own {
                        b[c][i]
                    } else {
                        0.0
                    };
                }
            }
        }
    }
    fn listen(&mut self) {
        while let Ok(m) = self.rx.pop() {
            match m {
                Msg::Start(v) if self.voices.len() < MOST => self.voices.push(v),
                Msg::Start(v) => drop(self.back.push(Back::Done(v))),
                Msg::Set(id, p) => self.with(id, |v| v.set(p)),
                Msg::Shape(id, s) => self.with(id, |v| v.shape(s)),
                Msg::Stop(id, t) => self.with(id, |v| v.stop(t)),
                Msg::Buses(d) => self.rebuild(d),
                Msg::Bus(i, s) => {
                    if let Some(b) = self.buses.get_mut(i)
                        && s.gain.is_finite()
                    {
                        // Das Verhältnis zu 0 Hz gibt es nicht, und der Bus bliebe für immer dumpf
                        b.goal = BusSet { cutoff: s.cutoff.max(10.0), ..s };
                    }
                }
                Msg::Space(s) => self.space.set(&s),
                Msg::Music(t) => self.score.tell(t, &mut self.back),
                Msg::Volume(v, t) => (self.volume[1], self.volume[2]) = (v, t),
                Msg::Master(top, aim) => (self.top, self.aim) = (top, aim),
                Msg::Speakers(s) => self.speakers = s,
            }
        }
    }
    fn with(&mut self, id: u32, f: impl FnOnce(&mut Voice)) {
        if let Some(v) = self.voices.iter_mut().find(|v| v.id == id) {
            f(v);
        }
    }
    /// Neues Mischpult. Kommt nur beim Laden und beim Ändern der Datei vor, deshalb darf es hier Speicher belegen
    fn rebuild(&mut self, d: Vec<BusDesc>) {
        let old = std::mem::take(&mut self.buses);
        self.music = d.iter().position(|b| b.name == "music").unwrap_or(MASTER);
        self.levels = vec![-120.0; d.len()];
        for d in d {
            let mut b = Bus::new(d);
            if let Some(o) = old.iter().find(|o| o.d.name == b.d.name) {
                b.inherit(o);
            }
            self.buses.push(b);
        }
        for v in &mut self.voices {
            let name = old.get(v.bus).map(|b| b.d.name.as_str());
            v.bus = self.buses.iter().position(|b| Some(b.d.name.as_str()) == name).unwrap_or(MASTER);
        }
    }
    fn block(&mut self, n: usize) {
        self.buses.iter_mut().for_each(|b| b.clear());
        let mut desk = Desk {
            buses: &mut self.buses,
            bed: &mut self.space.bed,
            corners: &self.space.corners,
            lines: &mut self.space.lines,
            speakers: self.speakers,
            missed: self.missed,
        };
        let mut i = 0;
        while i < self.voices.len() {
            if self.voices[i].run(n, &mut desk) {
                i += 1;
            } else {
                let v = self.voices.swap_remove(i);
                let _ = self.back.push(Back::Done(v));
            }
        }
        self.missed = desk.missed;
        self.score.run(n, &mut self.buses[self.music].buf[..], &mut self.back, &mut self.missed);
        self.reverb(n);
        for i in (1..self.buses.len()).rev() {
            let (a, b) = self.buses.split_at_mut(i);
            b[0].run(n, self.speakers, &self.levels);
            let to = &mut a[b[0].d.parent.min(i - 1)].buf;
            for (o, x) in to.iter_mut().zip(b[0].buf.iter()).take(self.speakers.channels()) {
                o[..n].iter_mut().zip(&x[..n]).for_each(|(o, x)| *o += x);
            }
        }
        self.master(n);
        for i in 0..self.buses.len() {
            self.levels[i] = self.buses[i].level();
            let up = if i == MASTER { 1.0 } else { self.buses[self.buses[i].d.parent.min(i - 1)].chain };
            self.buses[i].chain = if i == MASTER { 1.0 } else { up * self.buses[i].own() };
        }
        self.count += n as u64;
    }
    /// Was die Busse in den Raum schicken, mit der Lautstärke, die sie selbst haben
    fn reverb(&mut self, n: usize) {
        let mut x = [0.0; BLOCK];
        for b in &self.buses {
            x[..n].iter_mut().zip(&b.send[..n]).for_each(|(x, s)| *x += s * b.chain);
        }
        self.space.run(&x[..n], self.speakers, &mut self.buses[SPACE].buf[..]);
    }
    fn master(&mut self, n: usize) {
        let c = self.speakers.channels();
        self.buses[MASTER].run(n, self.speakers, &self.levels);
        let secs = n as f32 / RATE as f32;
        if let Some(aim) = self.aim.filter(|_| self.loudness.short() > -50.0) {
            // Wie ein Tonmeister am Regler: langsam, und nie mehr als 6 dB
            let off = (aim - self.loudness.integrated()).clamp(-6.0, 6.0);
            self.rider += (crate::gain(off) - self.rider) * (1.0 - (-secs / 8.0).exp());
        }
        let [now, goal, t] = self.volume;
        let to = if t <= secs { goal } else { now + (goal - now) * secs / t };
        self.volume = [to, goal, (t - secs).max(0.0)];
        let out = &mut self.buses[MASTER].buf[..c];
        for b in out.iter_mut() {
            for (i, x) in b[..n].iter_mut().enumerate() {
                *x *= self.rider * (now + (to - now) * (i + 1) as f32 / n as f32);
            }
        }
        self.limiter.run(self.top, out, n);
        // Der Basskanal zählt bei der Lautheit nicht mit
        const HEARD: [usize; 7] = [0, 1, 2, 4, 5, 6, 7];
        let heard: [&[f32]; 7] = HEARD.map(|i| out.get(i).map_or(&[][..], |b| &b[..n]));
        self.loudness.run(&heard[..if c == 2 { 2 } else { c - 1 }]);
    }
    pub fn report(&self, r: &mut Report) {
        r.buses.clear();
        r.buses.extend(self.buses.iter().map(|b| [b.level(), crate::db(b.peak), b.squeezed(), b.ducks()]));
        r.loudness = [self.loudness.momentary(), self.loudness.short(), self.loudness.integrated()];
        (r.peak, r.limited) = (crate::db(self.loudness.peak), crate::db(self.limiter.by));
        (r.voices, r.halls) = (self.voices.len(), self.space.ringing());
        (r.music, r.missed) = (self.score.place(), self.missed);
        r.time = self.count as f64 / RATE as f64;
    }
    /// Messung der Lautheit von vorn beginnen
    pub fn measure_again(&mut self) {
        self.loudness = Loudness::new(CHANNELS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clip::Pcm;
    use rtrb::RingBuffer;
    use std::sync::Arc;
    /// Ein Block Ton von rechts, dahinter so viel Stille in der Datei
    fn heard(rest: usize) -> Vec<f32> {
        let ((mut tx, rx), (back, _keep)) = (RingBuffer::new(8), RingBuffer::new(8));
        let mut m = Mixer::new(Speakers::Headphones, rx, back);
        let mut data = vec![12000i16; BLOCK];
        data.resize(BLOCK + rest, 0);
        let feed = Feed::Pcm { clip: Arc::new(Pcm { channels: 1, data }), at: 0, looped: false };
        let p = Params { dir: glam::Vec3::X, ..Default::default() };
        assert!(tx.push(Msg::Start(Box::new(Voice::new(1, MASTER, feed, true, p, 0.0, 0.0, false)))).is_ok());
        let mut out = vec![0.0; BLOCK * 2 * 4];
        m.render(&mut out, 2);
        out
    }
    #[test]
    fn senseless_values_do_not_stay_in_the_mixer() {
        let ((mut tx, rx), (back, _keep)) = (RingBuffer::new(8), RingBuffer::new(8));
        let mut m = Mixer::new(Speakers::Stereo, rx, back);
        let clip = Arc::new(Pcm { channels: 1, data: vec![12000; 48000] });
        let mut play = |id, pitch| {
            let feed = Feed::Pcm { clip: clip.clone(), at: 0, looped: true };
            let v = Voice::new(id, SPACE, feed, true, Params { pitch, ..Default::default() }, 0.0, 0.0, false);
            assert!(tx.push(Msg::Start(Box::new(v))).is_ok());
            assert!(tx.push(Msg::Bus(SPACE, BusSet { gain: 1.0, cutoff: 0.0 })).is_ok());
            assert!(tx.push(Msg::Set(id, Params { gain: f32::NAN, ..Default::default() })).is_ok());
            let mut out = vec![0.0; 9600];
            m.render(&mut out, 2);
            assert!(tx.push(Msg::Bus(SPACE, BusSet::default())).is_ok());
            m.render(&mut out, 2);
            m.render(&mut out, 2);
            out[9000..].iter().map(|x| x.abs()).sum::<f32>() / 600.0
        };
        assert_eq!(play(1, f32::NAN), 0.0);
        assert!(play(2, 1.0) > 0.1);
    }
    #[test]
    fn a_sound_reaches_the_far_ear_to_its_last_bit() {
        let (a, b) = (heard(0), heard(BLOCK * 4));
        assert!(a.iter().any(|x| x.abs() > 0.05));
        let worst = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(worst < 1e-4, "{worst}");
    }
}
