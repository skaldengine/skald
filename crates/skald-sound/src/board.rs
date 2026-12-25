use crate::{
    RATE, Source,
    clip::{Job, Streams, open},
    device::{self, Device},
    mixer::{Back, Feed, Mixer, Msg, Report, Speakers},
};
use anyhow::Result;
use rtrb::{Consumer, Producer, RingBuffer};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        mpsc::{Sender, channel},
    },
    time::Duration,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Device(Option<Speakers>, String),
    Tape(Speakers),
}
enum Filler {
    Thread(Sender<Job>),
    Here(Streams),
}
pub struct Board {
    tx: Producer<Msg>,
    rx: Consumer<Back>,
    rest: VecDeque<Msg>,
    mixer: Arc<Mutex<Mixer>>,
    report: Arc<Mutex<Report>>,
    filler: Filler,
    device: Option<Device>,
}
impl Board {
    pub fn open(t: Target) -> Result<Self> {
        let (tx, orders) = RingBuffer::new(4096);
        let (back, rx) = RingBuffer::new(1024);
        let start = if let Target::Tape(s) = t { s } else { Speakers::Stereo };
        let mixer = Arc::new(Mutex::new(Mixer::new(start, orders, back)));
        let report = Arc::new(Mutex::new(Report { loudness: [-120.0; 3], ..Default::default() }));
        let (filler, device) = match t {
            Target::Tape(_) => (Filler::Here(Streams::default()), None),
            Target::Device(s, n) => (Filler::Thread(fill()?), Some(Device::open(mixer.clone(), report.clone(), s, n)?)),
        };
        Ok(Self { tx, rx, rest: VecDeque::new(), mixer, report, filler, device })
    }
    pub fn send(&mut self, m: Msg) {
        self.rest.push_back(m);
        self.push();
    }
    fn push(&mut self) {
        while let Some(m) = self.rest.pop_front() {
            if let Err(rtrb::PushError::Full(m)) = self.tx.push(m) {
                self.rest.push_front(m);
                break;
            }
        }
    }
    pub fn back(&mut self) -> Option<Back> {
        self.push();
        self.rx.pop().ok()
    }
    pub fn feed(&mut self, s: &Source, looped: bool, from: f32) -> Result<Feed> {
        let at = (from.max(0.0) * RATE as f32) as usize;
        Ok(match s {
            Source::Pcm(p) => {
                let n = (p.data.len() / p.channels).max(1);
                Feed::Pcm { clip: p.clone(), at: if looped { at % n } else { at }, looped }
            }
            Source::Coded(c) => {
                let (s, j) = open(c, looped, at)?;
                match &mut self.filler {
                    Filler::Thread(t) => drop(t.send(j)),
                    Filler::Here(s) => s.add(j),
                }
                Feed::Stream(s)
            }
        })
    }
    pub fn record(&mut self, n: usize) -> Vec<f32> {
        let Filler::Here(s) = &mut self.filler else { return vec![] };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        let c = m.speakers().channels();
        let mut out = vec![0.0; n * c];
        for part in out.chunks_mut(2048 * c) {
            s.fill();
            m.render(part, c);
        }
        m.report(&mut self.report.lock().unwrap_or_else(|e| e.into_inner()));
        out
    }
    pub fn report(&self) -> Report {
        self.report.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn measure_again(&self) {
        self.mixer.lock().unwrap_or_else(|e| e.into_inner()).measure_again();
    }
    pub fn speakers(&self) -> Speakers {
        self.device.as_ref().map_or_else(|| self.mixer.lock().map_or(Speakers::Stereo, |m| m.speakers()), |d| d.now())
    }
    pub fn set_speakers(&mut self, s: Option<Speakers>) {
        match &self.device {
            Some(d) => d.want(s),
            None => self.send(Msg::Speakers(s.unwrap_or_default())),
        }
    }
    pub fn set_device(&self, name: &str) {
        if let Some(d) = &self.device {
            d.move_to(name);
        }
    }
    pub fn device(&self) -> Option<String> {
        self.device.as_ref().map(device::Device::name).filter(|n| !n.is_empty())
    }
}
fn fill() -> Result<Sender<Job>> {
    let (tx, rx) = channel::<Job>();
    std::thread::Builder::new().name("sound streams".into()).spawn(move || {
        let mut s = Streams::default();
        loop {
            let first = if s.is_empty() { rx.recv().ok() } else { rx.recv_timeout(Duration::from_millis(15)).ok() };
            match first {
                Some(j) => s.add(j),
                None if s.is_empty() => return,
                None => {}
            }
            rx.try_iter().for_each(|j| s.add(j));
            s.fill();
        }
    })?;
    Ok(tx)
}
