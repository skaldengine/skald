//! Das Mikrofon. Das Gerät ist so lange belegt, wie es dieses Ding hier gibt, und nimmt nur auf, solange [`Mic::listen`]
//! es sagt.
use super::FRAME;
use crate::{RATE, dsp::Resample};
use anyhow::{Context, Result, bail};
use cpal::{
    SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{Sender, channel},
};

pub struct Mic {
    rx: Consumer<f32>,
    lost: Arc<AtomicBool>,
    on: bool,
    /// Aufnehmen oder nicht. Endet mit ihm, und damit gibt der Thread das Gerät frei
    tell: Sender<bool>,
}
impl Mic {
    /// `name` aus [`names`], leer oder unbekannt = das des Betriebssystems. Kehrt gleich zurück, das Öffnen dauert.
    /// Aufgenommen wird noch nichts
    pub fn open(name: &str) -> Result<Self> {
        let (tx, rx) = RingBuffer::new(RATE as usize / 2);
        let (tell, told) = channel::<bool>();
        let lost = Arc::new(AtomicBool::new(false));
        let (bad, name) = (lost.clone(), name.to_string());
        std::thread::Builder::new().name("microphone".into()).spawn(move || match start(&name, tx, &bad) {
            Ok(stream) => {
                // Auf manchen Systemen läuft es schon, sobald es offen ist
                let _ = stream.pause();
                while let Ok(on) = told.recv() {
                    // Was sich nicht anhalten lässt, wird ganz zugemacht
                    if (if on { stream.play() } else { stream.pause() }).is_err() {
                        bad.store(true, Ordering::Relaxed);
                        return;
                    }
                }
            }
            Err(e) => {
                log::warn!("The microphone could not be opened: {e:#}");
                bad.store(true, Ordering::Relaxed);
            }
        })?;
        Ok(Self { rx, lost, on: false, tell })
    }
    /// Aufnehmen, oder sofort damit aufhören. Was von davor noch daliegt, geht niemanden etwas an
    pub fn listen(&mut self, on: bool) {
        if self.on != on {
            self.on = on;
            let _ = self.tell.send(on);
            self.forget();
        }
        if !on {
            self.forget();
        }
    }
    /// Ging nicht auf, oder jemand hat es abgezogen
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
    /// Die nächsten 20 ms, wenn sie schon da sind
    pub fn frame(&mut self) -> Option<[f32; FRAME]> {
        if self.rx.slots() < FRAME {
            return None;
        }
        Some(std::array::from_fn(|_| self.rx.pop().unwrap_or(0.0)))
    }
    fn forget(&mut self) {
        while self.rx.pop().is_ok() {}
    }
}
fn all() -> Vec<(String, cpal::Device)> {
    let all = cpal::default_host().input_devices().map(|d| d.collect::<Vec<_>>()).unwrap_or_default();
    all.into_iter().filter_map(|d| Some((d.description().ok()?.name().to_string(), d))).collect()
}
/// Namen aller Mikrofone. Dauert ein paar Millisekunden
pub fn names() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for (n, _) in all() {
        if !v.contains(&n) {
            v.push(n);
        }
    }
    v
}
fn start(name: &str, tx: Producer<f32>, bad: &Arc<AtomicBool>) -> Result<cpal::Stream> {
    let own = if name.is_empty() { None } else { all().into_iter().find(|d| d.0 == name) };
    let d = own.map(|d| d.1).or_else(|| cpal::default_host().default_input_device());
    let d = d.context("there is no microphone")?;
    let c = d.default_input_config()?;
    let (channels, rate, format, config) = (c.channels() as usize, c.sample_rate(), c.sample_format(), c.config());
    let resample = (rate != RATE).then(|| Resample::new(rate, RATE));
    let mut to = In { channels: channels.max(1), resample, flat: vec![], ready: vec![], tx };
    let bad = bad.clone();
    let failed = move |e: cpal::Error| {
        if matches!(e.kind(), cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated) {
            bad.store(true, Ordering::Relaxed);
        }
    };
    // Kein `play`: Ob aufgenommen wird, entscheidet `listen`
    Ok(match format {
        SampleFormat::F32 => {
            d.build_input_stream(config, move |x: &[f32], _: &_| to.run(x.iter().copied()), failed, None)?
        }
        SampleFormat::I16 => {
            let f = move |x: &[i16], _: &_| to.run(x.iter().map(|x| *x as f32 / 32768.0));
            d.build_input_stream(config, f, failed, None)?
        }
        SampleFormat::I32 => {
            let f = move |x: &[i32], _: &_| to.run(x.iter().map(|x| *x as f32 / 2147483648.0));
            d.build_input_stream(config, f, failed, None)?
        }
        f => bail!("it gives samples as {f}, which is not supported"),
    })
}
/// Läuft auf dem Thread des Geräts
struct In {
    channels: usize,
    resample: Option<Resample>,
    flat: Vec<[f32; 2]>,
    ready: Vec<[f32; 2]>,
    tx: Producer<f32>,
}
impl In {
    /// Alle Kanäle zu einem, in der Rate des Mischers. Holt niemand etwas ab, fällt das Neue weg
    fn run(&mut self, mut x: impl Iterator<Item = f32>) {
        self.flat.clear();
        while let Some(a) = x.next() {
            let sum = a + x.by_ref().take(self.channels - 1).sum::<f32>();
            self.flat.push([sum / self.channels as f32; 2]);
        }
        let ready = match &mut self.resample {
            Some(r) => {
                self.ready.clear();
                r.run(&self.flat, &mut self.ready);
                &self.ready
            }
            None => &self.flat,
        };
        for x in ready {
            let _ = self.tx.push(x[0]);
        }
    }
}
