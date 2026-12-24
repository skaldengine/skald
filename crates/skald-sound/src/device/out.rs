//! Der Ton eines geöffneten Geräts: vom Mischer holen und an seine Rate, Kanäle und Zahlen anpassen.
use super::{Open, Shared, State, choose};
use crate::{
    BLOCK, RATE,
    dsp::Resample,
    mixer::{Mixer, Report, Speakers},
};
use anyhow::Result;
use cpal::{
    SampleFormat,
    traits::{DeviceTrait, StreamTrait},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Instant,
};

pub(super) fn start(id: String, d: &cpal::Device, (m, r): &Shared, s: &Mutex<State>) -> Result<Open> {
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
        beat: Arc::default(),
    };
    let beat = out.beat.clone();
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
    Ok(Open { id, lost, beat, last: 0, still: 0, _stream: stream })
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
    beat: Arc<AtomicU32>,
}
impl Out {
    fn run(&mut self, x: &mut [f32]) {
        self.beat.fetch_add(1, Ordering::Relaxed);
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
