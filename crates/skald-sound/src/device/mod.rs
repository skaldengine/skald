//! Das Ausgabegerät: öffnen und wechseln, wenn ein anderes zum Standard wird oder seines verschwindet.
mod out;

use crate::{
    RATE,
    mixer::{Mixer, Report, Speakers},
};
use anyhow::{Context, Result};
use cpal::{
    DeviceType,
    traits::{DeviceTrait, HostTrait},
};
use out::start;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};

struct State {
    name: String,
    now: Speakers,
    want: Option<Speakers>,
    /// Gewünschtes Gerät, leer = das des Betriebssystems
    wish: String,
}
pub struct Device {
    state: Arc<Mutex<State>>,
    /// Weckt den Thread, mit `None` endet er
    tx: Sender<Option<()>>,
}
impl Drop for Device {
    fn drop(&mut self) {
        let _ = self.tx.send(None);
    }
}
type Shared = (Arc<Mutex<Mixer>>, Arc<Mutex<Report>>);

impl Device {
    pub fn open(m: Arc<Mutex<Mixer>>, r: Arc<Mutex<Report>>, want: Option<Speakers>, wish: String) -> Result<Self> {
        let state = Arc::new(Mutex::new(State { name: String::new(), now: Speakers::Stereo, want, wish }));
        let (tx, rx) = channel();
        let (said, first) = channel();
        let s = state.clone();
        std::thread::Builder::new().name("sound device".into()).spawn(move || watch(&(m, r), &s, &rx, &said))?;
        first.recv().context("the sound thread ended early")?;
        Ok(Self { state, tx })
    }
    pub fn name(&self) -> String {
        self.state.lock().map(|s| s.name.clone()).unwrap_or_default()
    }
    pub fn now(&self) -> Speakers {
        self.state.lock().map_or(Speakers::Stereo, |s| s.now)
    }
    pub fn move_to(&self, name: &str) {
        if let Ok(mut s) = self.state.lock() {
            if s.wish == name {
                return;
            }
            s.wish = name.into();
        }
        let _ = self.tx.send(Some(()));
    }
    pub fn want(&self, s: Option<Speakers>) {
        if let Ok(mut st) = self.state.lock() {
            // Sonst risse der Ton bei jedem Speichern von `sound.toml` kurz ab
            if st.want == s {
                return;
            }
            st.want = s;
        }
        let _ = self.tx.send(Some(()));
    }
}
/// So oft sieht der Thread nach, ob das Gerät noch da ist
const LOOK: Duration = Duration::from_millis(700);
/// So oft rechnet er selbst, solange es keines gibt
const ALONE: Duration = Duration::from_millis(20);
/// So viele Runden ohne einen einzigen Ton, dann ist das Gerät weg, auch wenn es das nicht gemeldet hat
const DEAD: u32 = 3;

struct Open {
    id: String,
    lost: Arc<AtomicBool>,
    /// Zählt, wie oft das Gerät nach Ton gefragt hat
    beat: Arc<AtomicU32>,
    last: u32,
    still: u32,
    _stream: cpal::Stream,
}
impl Open {
    /// Einmal je Runde: Spielt es noch?
    fn plays(&mut self) -> bool {
        let n = self.beat.load(Ordering::Relaxed);
        self.still = if n == self.last { self.still + 1 } else { 0 };
        self.last = n;
        self.still < DEAD && !self.lost.load(Ordering::Relaxed)
    }
}
/// Ohne Gerät läuft alles stumm weiter. Sonst stauten sich die Aufträge, und später käme alles auf einmal
struct Alone {
    since: Instant,
    buf: Vec<f32>,
}
impl Alone {
    fn run(&mut self, (m, r): &Shared) {
        let secs = self.since.elapsed().as_secs_f32().min(0.2);
        self.since = Instant::now();
        self.buf.resize((secs * RATE as f32) as usize * 2, 0.0);
        let Ok(mut m) = m.lock() else { return };
        m.render(&mut self.buf, 2);
        if let Ok(mut r) = r.lock() {
            m.report(&mut r);
            r.load = 0.0;
        }
    }
}
/// Hält das Gerät offen. Wechselt der Nutzer es oder zieht er den Stecker, geht es auf dem nächsten weiter, und gibt es
/// keines, sobald wieder eines da ist
fn watch(m: &Shared, s: &Mutex<State>, rx: &Receiver<Option<()>>, said: &Sender<()>) {
    let mut open: Option<Open> = None;
    let mut alone = Alone { since: Instant::now(), buf: vec![] };
    let mut told = false;
    loop {
        let wish = s.lock().map(|s| s.wish.clone()).unwrap_or_default();
        let id = find(&wish).and_then(|d| Some((d.id().ok()?.to_string(), d)));
        let plays = open.as_mut().is_some_and(Open::plays);
        let same = plays && matches!((&id, &open), (Some((a, _)), Some(b)) if *a == b.id);
        if !same {
            drop(open.take());
            match id.context("there is no output device").and_then(|(id, d)| start(id, &d, m, s)) {
                Ok(o) => (open, told) = (Some(o), false),
                Err(e) => {
                    if !told {
                        log::warn!("No sound: {e:#}. It begins as soon as a device works");
                    }
                    told = true;
                    if let Ok(mut s) = s.lock() {
                        s.name.clear();
                    }
                }
            }
        }
        // Wer das Spiel öffnet, wartet auf den ersten Versuch
        let _ = said.send(());
        let end = Instant::now() + LOOK;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            match rx.recv_timeout(if open.is_some() { left } else { left.min(ALONE) }) {
                Ok(None) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(Some(())) => {
                    // Mehrere Wünsche kurz hintereinander: Nur der letzte Stand zählt
                    if rx.try_iter().any(|x| x.is_none()) {
                        return;
                    }
                    open = None;
                    break;
                }
                Err(RecvTimeoutError::Timeout) if open.is_none() => alone.run(m),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }
}
fn all() -> Vec<(String, cpal::Device)> {
    let all = cpal::default_host().output_devices().map(|d| d.collect::<Vec<_>>()).unwrap_or_default();
    all.into_iter().filter_map(|d| Some((d.description().ok()?.name().to_string(), d))).collect()
}
/// Namen aller Ausgabegeräte. Dauert ein paar Millisekunden
pub fn names() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for (n, _) in all() {
        if !v.contains(&n) {
            v.push(n);
        }
    }
    v
}
/// Fehlt das gewünschte, so lange das des Betriebssystems, bis es wieder da ist
fn find(name: &str) -> Option<cpal::Device> {
    let own = if name.is_empty() { None } else { all().into_iter().find(|d| d.0 == name) };
    own.map(|d| d.1).or_else(|| cpal::default_host().default_output_device())
}
/// Was zu Gerät und Wunsch passt
fn choose(d: &cpal::Device, channels: usize, want: Option<Speakers>) -> Speakers {
    let phones = d.description().is_ok_and(|d| {
        let n = d.name().to_lowercase();
        let named = ["headphone", "headset", "kopfhörer", "earbud", "airpods", "buds"].iter().any(|w| n.contains(w));
        named || matches!(d.device_type(), DeviceType::Headphones | DeviceType::Headset)
    });
    let auto = match channels {
        8.. => Speakers::Seven,
        6 | 7 => Speakers::Five,
        _ if phones => Speakers::Headphones,
        _ => Speakers::Stereo,
    };
    want.filter(|w| w.channels() <= channels.max(2)).unwrap_or(auto)
}
