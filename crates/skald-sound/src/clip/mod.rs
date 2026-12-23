//! Klangdateien: WAV, Ogg Vorbis, Ogg Opus, FLAC und MP3. Kurzes liegt entpackt im Speicher, Langes bleibt gepackt
//! und wird beim Spielen nach und nach entpackt.
mod library;
mod opus;
mod reader;
mod stream;
mod vorbis;
mod wav;

pub use library::{Library, names_in};
pub use opus::encode;
pub use reader::Reader;
pub use stream::{Job, Stream, Streams, open};
pub use wav::{save, write as write_wav};

use crate::RATE;
use anyhow::{Result, bail};
use std::sync::Arc;

/// Was höchstens so lange dauert, liegt entpackt im Speicher (s)
const SHORT: f32 = 6.0;
/// Endungen, die gelesen werden. Gibt es einen Namen doppelt, zählt die vordere.
pub const KINDS: [&str; 5] = ["wav", "opus", "ogg", "flac", "mp3"];

/// Fertig entpackt, 48 kHz, die Kanäle abwechselnd
pub struct Pcm {
    pub channels: usize,
    pub data: Vec<i16>,
}
/// Noch gepackt
pub struct Coded {
    bytes: Vec<u8>,
    kind: Kind,
    channels: usize,
    rate: u32,
    /// Länge in der eigenen Rate
    frames: usize,
}
enum Kind {
    Wav(wav::Layout),
    Vorbis,
    Opus(opus::Index),
}
#[derive(Clone)]
pub enum Source {
    Pcm(Arc<Pcm>),
    Coded(Arc<Coded>),
}

impl Coded {
    fn parse(bytes: Vec<u8>) -> Result<Self> {
        let has = |w: &[u8]| bytes[..bytes.len().min(120)].windows(w.len()).any(|x| x == w);
        let (kind, channels, rate, frames) = if bytes.starts_with(b"RIFF") {
            let w = wav::parse(&bytes)?;
            let (c, r, n) = (w.channels, w.rate, w.frames());
            (Kind::Wav(w), c, r, n)
        } else if has(b"OpusHead") {
            let i = opus::index(&bytes)?;
            let (c, n) = (i.channels, i.frames);
            (Kind::Opus(i), c, RATE, n)
        } else if has(b"\x01vorbis") {
            let (c, r, n) = vorbis::head(&bytes)?;
            (Kind::Vorbis, c, r, n)
        } else {
            bail!("this is neither WAV nor Ogg");
        };
        if channels == 0 || channels > 8 || rate == 0 {
            bail!("{channels} channels at {rate} Hz cannot be played");
        }
        Ok(Self { bytes, kind, channels: channels.min(2), rate, frames })
    }
}
impl Source {
    /// Aus dem Inhalt einer Datei
    pub fn new(bytes: Vec<u8>) -> Result<Self> {
        let whole = bytes.starts_with(b"fLaC") || bytes.starts_with(b"ID3") || bytes.starts_with(&[0xff]);
        if whole {
            let (channels, rate, x) = vorbis::all(bytes)?;
            return Ok(Self::keep(channels, &reader::convert(rate, x)));
        }
        let c = Arc::new(Coded::parse(bytes)?);
        if c.frames as f32 / c.rate as f32 > SHORT {
            return Ok(Self::Coded(c));
        }
        let channels = c.channels;
        Ok(Self::keep(channels, &Reader::new(c)?.rest()?))
    }
    fn keep(channels: usize, x: &[[f32; 2]]) -> Self {
        let q = |x: f32| (x * 32767.0).round().clamp(-32768.0, 32767.0) as i16;
        let data = match channels {
            1 => x.iter().map(|x| q(x[0])).collect(),
            _ => x.iter().flat_map(|x| x.map(q)).collect(),
        };
        Self::Pcm(Arc::new(Pcm { channels: if channels == 1 { 1 } else { 2 }, data }))
    }
    pub fn channels(&self) -> usize {
        match self {
            Self::Pcm(p) => p.channels,
            Self::Coded(c) => c.channels,
        }
    }
    /// Dauer in Sekunden
    pub fn secs(&self) -> f32 {
        match self {
            Self::Pcm(p) => (p.data.len() / p.channels) as f32 / RATE as f32,
            Self::Coded(c) => c.frames as f32 / c.rate as f32,
        }
    }
    /// Platz im Speicher in Bytes
    pub fn size(&self) -> usize {
        match self {
            Self::Pcm(p) => p.data.len() * 2,
            Self::Coded(c) => c.bytes.len(),
        }
    }
    /// Alles auf einmal, links und rechts, 48 kHz
    pub fn samples(&self) -> Result<Vec<[f32; 2]>> {
        match self {
            Self::Pcm(p) => {
                Ok(p.data.chunks(p.channels).map(|c| [c[0], c[p.channels - 1]].map(|x| x as f32 / 32767.0)).collect())
            }
            Self::Coded(c) => Reader::new(c.clone())?.rest(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(secs: f32) -> Vec<[f32; 2]> {
        let w = |i: usize, hz: f32| 0.5 * (i as f32 * hz * std::f32::consts::TAU / RATE as f32).sin();
        (0..(secs * RATE as f32) as usize).map(|i| [w(i, 440.0), w(i, 660.0)]).collect()
    }
    fn differ(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
        let e: f32 = a.iter().zip(b).map(|(a, b)| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sum();
        (e / a.len() as f32).sqrt()
    }
    #[test]
    fn wav_and_opus_keep_length_and_sound() {
        let x = tone(1.3);
        let w = Source::new(write_wav(&x, 2)).unwrap();
        assert!((w.secs() - 1.3).abs() < 1e-4 && differ(&x, &w.samples().unwrap()) < 1e-4);
        let o = encode(&x, 2, 128_000).unwrap();
        assert!(o.len() < 40_000);
        let o = Source::new(o).unwrap().samples().unwrap();
        assert_eq!(o.len(), x.len());
        assert!(differ(&x[2000..60000], &o[2000..60000]) < 0.02, "{}", differ(&x, &o));
    }
    #[test]
    fn long_clips_loop_without_a_gap() {
        // 7 s, ganze Schwingungen: Hinter der Naht muss es weitergehen, als wäre nichts gewesen
        let x = tone(7.0);
        let Source::Coded(c) = Source::new(encode(&x, 2, 128_000).unwrap()).unwrap() else { panic!() };
        let mut r = Reader::new(c).unwrap();
        r.looped = true;
        r.seek(6 * RATE as usize).unwrap();
        let mut y = vec![];
        while y.len() < 2 * RATE as usize {
            assert!(r.more(&mut y).unwrap());
        }
        assert!(differ(&x[..RATE as usize * 2], &y[..RATE as usize * 2]) < 0.03);
    }
}
