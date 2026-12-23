//! Das Ausgabegerät: öffnen, wechseln, wenn ein anderes zum Standard wird, und an seine Rate anpassen.
use crate::{
    BLOCK, RATE,
    dsp::Resample,
    mixer::{Mixer, Report, Speakers},
};
use anyhow::{Context, Result};
use cpal::{
    DeviceType, SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender, channel},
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
        first.recv().context("the sound thread ended early")??;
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
            s.wish = name.into();
        }
        let _ = self.tx.send(Some(()));
    }
    pub fn want(&self, s: Option<Speakers>) {
        if let Ok(mut st) = self.state.lock() {
            st.want = s;
        }
        let _ = self.tx.send(Some(()));
    }
}
/// Hält das Gerät offen. Wechselt der Nutzer es oder zieht er den Stecker, geht es auf dem nächsten weiter
fn watch(m: &Shared, s: &Mutex<State>, rx: &Receiver<Option<()>>, said: &Sender<Result<()>>) {
    let mut open: Option<(String, cpal::Stream, Arc<AtomicBool>)> = None;
    let mut told = false;
    loop {
        let wish = s.lock().map(|s| s.wish.clone()).unwrap_or_default();
        let id = find(&wish).and_then(|d| Some((d.id().ok()?.to_string(), d)));
        let same =
            matches!((&id, &open), (Some((a, _)), Some((b, _, lost))) if a == b && !lost.load(Ordering::Relaxed));
        if !same {
            drop(open.take());
            let r = id.context("there is no output device").and_then(|(id, d)| Ok((id, start(&d, m, s)?)));
            let r = r.map(|(id, (st, lost))| open = Some((id, st, lost)));
            if !told {
                told = true;
                let bad = r.is_err();
                let _ = said.send(r);
                if bad {
                    return;
                }
            }
        }
        match rx.recv_timeout(Duration::from_millis(700)) {
            Ok(None) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            // Andere Lautsprecher gewünscht: neu öffnen
            Ok(Some(())) => open = None,
            Err(_) => {}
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
fn start(d: &cpal::Device, (m, r): &Shared, s: &Mutex<State>) -> Result<(cpal::Stream, Arc<AtomicBool>)> {
    let c = d.default_output_config()?;
    let (channels, rate, format) = (c.channels() as usize, c.sample_rate(), c.sample_format());
    let config = c.config();
    let name = d.description().map(|d| d.name().to_string()).unwrap_or_default();
    let mode = {
        let mut s = s.lock().unwrap_or_else(|e| e.into_inner());
        s.now = choose(d, channels, s.want);
        s.name = name.clone();
        s.now
    };
    let mut out = Out {
        m: m.clone(),
        r: r.clone(),
        mode,
        channels,
        rate,
        resample: [
            Resample::new(RATE, rate),
            Resample::new(RATE, rate),
            Resample::new(RATE, rate),
            Resample::new(RATE, rate),
        ],
        ready: Default::default(),
        load: 0.0,
    };
    let lost = Arc::new(AtomicBool::new(false));
    let l = lost.clone();
    let failed = move |e: cpal::Error| {
        if matches!(e.kind(), cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated) {
            l.store(true, Ordering::Relaxed);
        }
    };
    let mut flat: Vec<f32> = vec![];
    let stream = match format {
        SampleFormat::F32 => d.build_output_stream(config, move |x: &mut [f32], _| out.run(x), failed, None)?,
        SampleFormat::I16 => {
            let f = move |x: &mut [i16], _: &_| {
                flat.resize(x.len(), 0.0);
                out.run(&mut flat);
                x.iter_mut().zip(&flat).for_each(|(x, y)| *x = (y * 32767.0) as i16);
            };
            d.build_output_stream(config, f, failed, None)?
        }
        SampleFormat::I32 => {
            let f = move |x: &mut [i32], _: &_| {
                flat.resize(x.len(), 0.0);
                out.run(&mut flat);
                x.iter_mut().zip(&flat).for_each(|(x, y)| *x = (*y as f64 * 2147483647.0) as i32);
            };
            d.build_output_stream(config, f, failed, None)?
        }
        f => anyhow::bail!("the output device wants samples as {f}, which is not supported"),
    };
    stream.play()?;
    log::info!("Sound: {name}, {mode:?}, {channels} channels, {rate} Hz");
    Ok((stream, lost))
}
/// Läuft auf dem Thread des Geräts
struct Out {
    m: Arc<Mutex<Mixer>>,
    r: Arc<Mutex<Report>>,
    mode: Speakers,
    channels: usize,
    rate: u32,
    /// Je zwei Kanäle
    resample: [Resample; 4],
    ready: [Vec<[f32; 2]>; 4],
    load: f32,
}
impl Out {
    fn run(&mut self, x: &mut [f32]) {
        let t = Instant::now();
        let m = self.m.clone();
        let Ok(mut m) = m.lock() else { return x.fill(0.0) };
        m.set_speakers(self.mode);
        if self.rate == RATE {
            m.render(x, self.channels)
        } else {
            self.convert(&mut m, x)
        }
        let secs = x.len() as f32 / (self.channels as f32 * self.rate as f32);
        self.load += (t.elapsed().as_secs_f32() / secs.max(1e-6) - self.load) * 0.02;
        if let Ok(mut r) = self.r.try_lock() {
            m.report(&mut r);
            r.load = self.load;
        }
    }
    fn convert(&mut self, m: &mut Mixer, x: &mut [f32]) {
        let (n, own) = (x.len() / self.channels, self.mode.channels());
        let pairs = own.div_ceil(2);
        let mut raw = [0.0; BLOCK * 8];
        while self.ready[0].len() < n {
            m.render(&mut raw[..BLOCK * own], own);
            for p in 0..pairs {
                let two: [[f32; 2]; BLOCK] = std::array::from_fn(|i| [raw[i * own + p * 2], raw[i * own + p * 2 + 1]]);
                self.resample[p].run(&two, &mut self.ready[p]);
            }
        }
        for (i, f) in x.chunks_mut(self.channels).enumerate() {
            // Ein einziger Lautsprecher spielt beide Seiten, wie in Mixer::render
            if let [x] = f {
                *x = (self.ready[0][i][0] + self.ready[0][i][1]) * 0.5;
                continue;
            }
            for (c, x) in f.iter_mut().enumerate() {
                *x = if c < own { self.ready[c / 2][i][c & 1] } else { 0.0 };
            }
        }
        self.ready.iter_mut().take(pairs).for_each(|r| drop(r.drain(..n)));
    }
}
