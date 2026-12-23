//! Eine gepackte Datei der Reihe nach entpacken, umgerechnet auf 48 kHz, auf Wunsch in Schleife.
use super::{Coded, Kind, opus, vorbis};
use crate::{RATE, dsp::Resample};
use anyhow::Result;
use std::sync::Arc;

enum Decoder {
    Wav(usize),
    Vorbis(Box<vorbis::Decoder>),
    Opus(opus::Decoder),
}
pub struct Reader {
    c: Arc<Coded>,
    d: Decoder,
    resample: Option<Resample>,
    pub looped: bool,
    raw: Vec<[f32; 2]>,
    done: bool,
}
impl Reader {
    pub fn new(c: Arc<Coded>) -> Result<Self> {
        let d = match &c.kind {
            Kind::Wav(_) => Decoder::Wav(0),
            Kind::Vorbis => Decoder::Vorbis(Box::new(vorbis::Decoder::new(c.clone())?)),
            Kind::Opus(i) => Decoder::Opus(opus::Decoder::new(i)?),
        };
        let resample = (c.rate != RATE).then(|| Resample::new(c.rate, RATE));
        Ok(Self { c, d, resample, looped: false, raw: vec![], done: false })
    }
    /// An diese Stelle springen (48 kHz)
    pub fn seek(&mut self, frame: usize) -> Result<()> {
        self.done = false;
        if let Some(r) = &mut self.resample {
            *r = Resample::new(self.c.rate, RATE);
        }
        let k = (frame as u64 * self.c.rate as u64 / RATE as u64) as usize;
        self.go(if self.looped { k % self.c.frames.max(1) } else { k })
    }
    fn go(&mut self, k: usize) -> Result<()> {
        match (&mut self.d, &self.c.kind) {
            (Decoder::Wav(i), _) => *i = k,
            (Decoder::Vorbis(d), _) => d.seek(k)?,
            (Decoder::Opus(d), Kind::Opus(i)) => d.seek(i, k),
            _ => {}
        }
        Ok(())
    }
    /// Das nächste Stück anhängen. `false`, wenn nichts mehr kommt
    pub fn more(&mut self, out: &mut Vec<[f32; 2]>) -> Result<bool> {
        if self.done {
            return Ok(false);
        }
        self.raw.clear();
        let mut go_on = self.next()?;
        if !go_on && self.looped && self.c.frames > 0 {
            self.go(0)?;
            go_on = self.next()?;
        }
        match &mut self.resample {
            Some(r) if go_on => r.run(&self.raw, out),
            Some(r) => r.finish(out),
            None => out.append(&mut self.raw),
        }
        self.done = !go_on;
        Ok(go_on)
    }
    fn next(&mut self) -> Result<bool> {
        match (&mut self.d, &self.c.kind) {
            (Decoder::Wav(i), Kind::Wav(l)) => {
                let end = (*i + 2048).min(l.frames());
                self.raw.extend((*i..end).map(|k| l.at(&self.c.bytes, k)));
                let some = *i < end;
                *i = end;
                Ok(some)
            }
            (Decoder::Vorbis(d), _) => d.more(&mut self.raw),
            (Decoder::Opus(d), Kind::Opus(i)) => d.more(i, &mut self.raw),
            _ => Ok(false),
        }
    }
    /// Alles bis zum Ende
    pub fn rest(mut self) -> Result<Vec<[f32; 2]>> {
        let mut out = vec![];
        self.looped = false;
        while self.more(&mut out)? {}
        Ok(out)
    }
}
/// Auf 48 kHz umrechnen
pub fn convert(rate: u32, x: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    if rate == RATE {
        return x;
    }
    let (mut r, mut out) = (Resample::new(rate, RATE), vec![]);
    r.run(&x, &mut out);
    r.finish(&mut out);
    out
}
