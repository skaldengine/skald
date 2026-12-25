//! Ogg Vorbis, dazu FLAC und MP3 am Stück, über `symphonia`.
use anyhow::{Context, Result, anyhow, ensure};
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    sync::Arc,
};
use symphonia::core::{
    codecs::audio::AudioDecoder,
    errors::Error,
    formats::{FormatReader, SeekMode, SeekTo, TrackType},
    io::{MediaSource, MediaSourceStream},
    units::Timestamp,
};

/// Kanäle, Rate und Länge aus der ersten und der letzten Seite
pub fn head(b: &[u8]) -> Result<(usize, u32, usize)> {
    let i = b.windows(7).position(|w| w == b"\x01vorbis").context("no Vorbis header")? + 11;
    let h = b.get(i..i + 5).context("the Vorbis header is cut off")?;
    let rate = u32::from_le_bytes([h[1], h[2], h[3], h[4]]);
    let last = b.windows(4).rposition(|w| w == b"OggS").context("no Ogg page")?;
    let end = b.get(last + 6..last + 14).context("the last Ogg page is cut off")?;
    Ok((h[0] as usize, rate, u64::from_le_bytes(end.try_into().unwrap()) as usize))
}

/// Bytes, die mehreren gehören, als Datei
struct Bytes(Arc<super::Coded>);
impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        &self.0.bytes
    }
}
struct Shared(Cursor<Bytes>);
impl Read for Shared {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(b)
    }
}
impl Seek for Shared {
    fn seek(&mut self, p: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(p)
    }
}
impl MediaSource for Shared {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.0.get_ref().as_ref().len() as u64)
    }
}

const MOST_BROKEN: u32 = 50;

pub struct Decoder {
    f: Box<dyn FormatReader>,
    d: Box<dyn AudioDecoder>,
    track: u32,
    channels: usize,
    rate: u32,
    drop: usize,
    flat: Vec<f32>,
    broken: u32,
}
impl Decoder {
    pub fn new(c: Arc<super::Coded>) -> Result<Self> {
        Self::open(Box::new(Shared(Cursor::new(Bytes(c)))))
    }
    fn open(m: Box<dyn MediaSource>) -> Result<Self> {
        let s = MediaSourceStream::new(m, Default::default());
        let probe = symphonia::default::get_probe();
        let f = probe.probe(&Default::default(), s, Default::default(), Default::default())?;
        let t = f.default_track(TrackType::Audio).context("there is no sound in this file")?;
        let p = t.codec_params.as_ref().and_then(|p| p.audio()).context("there is no sound in this file")?;
        let d = symphonia::default::get_codecs().make_audio_decoder(p, &Default::default())?;
        let rate = p.sample_rate.context("the sample rate is missing")?;
        let channels = p.channels.as_ref().map_or(2, |c| c.count());
        Ok(Self { track: t.id, channels, rate, d, f, drop: 0, flat: vec![], broken: 0 })
    }
    pub fn seek(&mut self, frame: usize) -> Result<()> {
        let to = SeekTo::Timestamp { ts: Timestamp::new(frame as i64), track_id: self.track };
        let s = self.f.seek(SeekMode::Accurate, to).map_err(|e| anyhow!("{e}"))?;
        self.d.reset();
        self.drop = (s.required_ts.get() - s.actual_ts.get()).max(0) as usize;
        Ok(())
    }
    pub fn more(&mut self, out: &mut Vec<[f32; 2]>) -> Result<bool> {
        let Some(p) = self.f.next_packet()? else { return Ok(false) };
        if p.track_id != self.track {
            return Ok(true);
        }
        let b = match self.d.decode(&p) {
            Ok(b) => b,
            Err(Error::DecodeError(_)) if self.broken < MOST_BROKEN => {
                self.broken += 1;
                return Ok(true);
            }
            Err(e) => return Err(e.into()),
        };
        self.broken = 0;
        self.flat.clear();
        b.copy_to_vec_interleaved(&mut self.flat);
        let n = self.flat.len() / self.channels;
        let from = self.drop.min(n);
        self.drop -= from;
        let c = self.channels;
        out.extend(self.flat.chunks_exact(c).skip(from).map(|x| [x[0], x[1.min(c - 1)]]));
        Ok(true)
    }
}
/// Ganze Datei: Kanäle, Rate, Töne
pub fn all(b: Vec<u8>) -> Result<(usize, u32, Vec<[f32; 2]>)> {
    let mut d = Decoder::open(Box::new(Cursor::new(b)))?;
    let mut out = vec![];
    while d.more(&mut out)? {}
    ensure!(!out.is_empty(), "the file is empty");
    Ok((d.channels, d.rate, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: usize = 1152;

    fn silent_mp3(frames: usize, broken: impl Fn(usize) -> bool) -> Vec<u8> {
        let one = |k: usize| {
            let mut f = vec![0u8; 417];
            f[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0]);
            if broken(k) {
                f[8..10].fill(0xff);
            }
            f
        };
        (0..frames).flat_map(one).collect()
    }
    #[test]
    fn one_damaged_packet_costs_only_itself() {
        let (channels, rate, whole) = all(silent_mp3(8, |_| false)).unwrap();
        assert_eq!((channels, rate, whole.len()), (2, 44100, 8 * LONG));
        assert_eq!(all(silent_mp3(8, |k| k == 3)).unwrap().2.len(), 7 * LONG);
    }
    #[test]
    fn nothing_but_damage_is_an_error() {
        assert!(all(silent_mp3(200, |k| k > 0)).is_err());
    }
}
