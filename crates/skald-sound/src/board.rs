//! Verbindung zwischen Spiel und Mischer. Das Spiel legt Aufträge in einen Ringspeicher und holt zurück, was der
//! Mischer nicht mehr braucht. Keiner wartet auf den anderen.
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

/// Wohin der Ton geht
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// Auf das Ausgabegerät mit diesem Namen, leer oder unbekannt = das des Betriebssystems
    Device(Option<Speakers>, String),
    /// Nirgendwohin. Wer ihn haben will, holt ihn mit [`Board::record`] ab
    Tape(Speakers),
}
enum Filler {
    Thread(Sender<Job>),
    Here(Streams),
}
pub struct Board {
    tx: Producer<Msg>,
    rx: Consumer<Back>,
    /// Was nicht mehr in den Ringspeicher passte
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
    /// Was der Mischer zurückgibt. Einmal je Bild
    pub fn back(&mut self) -> Option<Back> {
        self.push();
        self.rx.pop().ok()
    }
    /// Quelle zum Abspielen öffnen. `from` in Sekunden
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
    /// Ton der nächsten `n` Abtastungen, die Kanäle abwechselnd. Leer, wenn er aus den Lautsprechern kommt
    pub fn record(&mut self, n: usize) -> Vec<f32> {
        let Filler::Here(s) = &mut self.filler else { return vec![] };
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        let c = m.speakers().channels();
        let mut out = vec![0.0; n * c];
        // Kleine Stücke, damit der Vorrat der gepackten Dateien nie ausgeht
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
    /// Ausgabe wählen, `None` = was zum Gerät passt
    pub fn set_speakers(&mut self, s: Option<Speakers>) {
        match &self.device {
            Some(d) => d.want(s),
            None => self.send(Msg::Speakers(s.unwrap_or_default())),
        }
    }
    /// Auf ein anderes Gerät wechseln. Alles läuft dabei weiter
    pub fn set_device(&self, name: &str) {
        if let Some(d) = &self.device {
            d.move_to(name);
        }
    }
    /// Name des Ausgabegeräts. `None`, solange es keines gibt
    pub fn device(&self) -> Option<String> {
        self.device.as_ref().map(device::Device::name).filter(|n| !n.is_empty())
    }
}
/// Thread, der gepackte Dateien beim Spielen entpackt
fn fill() -> Result<Sender<Job>> {
    let (tx, rx) = channel::<Job>();
    std::thread::Builder::new().name("sound streams".into()).spawn(move || {
        let mut s = Streams::default();
        loop {
            // Schläft ganz, solange nichts läuft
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
