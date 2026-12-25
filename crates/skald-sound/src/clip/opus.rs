//! Ogg Opus: packen beim Ausliefern, entpacken beim Spielen. Bei 96 kbit/s hört man keinen Unterschied zum Original.
//! Die Bibliothek ist libopus, nach Rust übersetzt (BSD-3-Clause).
use crate::RATE;
use anyhow::{Context, Result, ensure};
use ogg::writing::PacketWriteEndInfo as End;
use unsafe_libopus as lib;

/// 20 ms
const FRAME: usize = 960;
/// So viele Pakete vor der gewünschten Stelle entpacken, bis der Entpacker eingeschwungen ist
const ROLL: usize = 4;

const AUDIO: i32 = 2049;
const SET_BITRATE: i32 = 4002;
const SET_COMPLEXITY: i32 = 4010;
const GET_LOOKAHEAD: i32 = 4027;
const RESET: i32 = 4028;

/// `x` in 48 kHz. `rate`: Bits je Sekunde
pub fn encode(x: &[[f32; 2]], channels: usize, rate: i32) -> Result<Vec<u8>> {
    let mut err = 0;
    #[allow(unsafe_code, reason = "called as the manual of libopus says, every buffer is large enough")]
    let e = unsafe { lib::opus_encoder_create(RATE as i32, channels as i32, AUDIO, &mut err) };
    ensure!(err == 0 && !e.is_null(), "the Opus encoder did not start ({err})");
    let mut skip = 0i32;
    unsafe {
        lib::opus_encoder_ctl!(e, SET_BITRATE, rate);
        lib::opus_encoder_ctl!(e, SET_COMPLEXITY, 10i32);
        lib::opus_encoder_ctl!(e, GET_LOOKAHEAD, &mut skip);
    }
    let skip = skip.max(0) as usize;
    let mut head = b"OpusHead\x01".to_vec();
    head.push(channels as u8);
    head.extend((skip as u16).to_le_bytes());
    head.extend(RATE.to_le_bytes());
    head.extend([0, 0, 0]);
    let mut tags = b"OpusTags".to_vec();
    tags.extend(5u32.to_le_bytes());
    tags.extend(b"skald");
    tags.extend(0u32.to_le_bytes());
    let mut w = ogg::PacketWriter::new(vec![]);
    w.write_packet(head, 1, End::EndPage, 0)?;
    w.write_packet(tags, 1, End::EndPage, 0)?;
    let packets = (x.len() + skip).div_ceil(FRAME).max(1);
    let mut out = vec![0u8; 4000];
    for k in 0..packets {
        let at = |i: usize| x.get(k * FRAME + i).copied().unwrap_or([0.0; 2]);
        let pcm: Vec<f32> = (0..FRAME * channels).map(|i| at(i / channels)[i % channels]).collect();
        let n = unsafe { lib::opus_encode_float(e, pcm.as_ptr(), FRAME as i32, out.as_mut_ptr(), out.len() as i32) };
        if n < 0 {
            unsafe { lib::opus_encoder_destroy(e) };
            anyhow::bail!("Opus could not encode ({n})");
        }
        let last = k + 1 == packets;
        // Die letzte Angabe sagt, wo der Klang wirklich endet
        let pos = if last { x.len() + skip } else { (k + 1) * FRAME };
        let end = if last { End::EndStream } else { End::NormalPacket };
        w.write_packet(out[..n as usize].to_vec(), 1, end, pos as u64)?;
    }
    unsafe { lib::opus_encoder_destroy(e) };
    Ok(w.into_inner())
}

/// Alle Pakete einer Datei
pub struct Index {
    pub channels: usize,
    pub frames: usize,
    skip: usize,
    packets: Vec<Vec<u8>>,
}
pub fn index(b: &[u8]) -> Result<Index> {
    let mut r = ogg::PacketReader::new(std::io::Cursor::new(b));
    let head = r.read_packet()?.context("the Opus file is empty")?.data;
    ensure!(head.len() >= 19 && head.starts_with(b"OpusHead"), "the Opus header is broken");
    ensure!(head[18] == 0 && head[9] <= 2, "Opus with more than two channels cannot be read");
    let (channels, skip) = (head[9] as usize, u16::from_le_bytes([head[10], head[11]]) as usize);
    r.read_packet()?;
    let (mut packets, mut end) = (vec![], 0);
    while let Some(p) = r.read_packet()? {
        end = end.max(p.absgp_page() as usize);
        packets.push(p.data);
    }
    Ok(Index { channels, frames: end.saturating_sub(skip), skip, packets })
}

/// Entpacker mit seiner Stelle in der Datei
pub struct Decoder {
    d: *mut lib::OpusDecoder,
    channels: usize,
    packet: usize,
    /// So viel vom nächsten Entpackten gehört noch nicht dazu
    drop: usize,
    /// Nächste Stelle, die herauskommt
    at: usize,
}
#[allow(unsafe_code, reason = "nobody else has this pointer")]
unsafe impl Send for Decoder {}
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { lib::opus_decoder_destroy(self.d) }
    }
}
impl Decoder {
    pub fn new(i: &Index) -> Result<Self> {
        let mut err = 0;
        let d = unsafe { lib::opus_decoder_create(RATE as i32, i.channels as i32, &mut err) };
        ensure!(err == 0 && !d.is_null(), "the Opus decoder did not start ({err})");
        Ok(Self { d, channels: i.channels, packet: 0, drop: i.skip, at: 0 })
    }
    pub fn seek(&mut self, i: &Index, frame: usize) {
        let goal = frame + i.skip;
        self.packet = (goal / FRAME).saturating_sub(ROLL);
        self.drop = goal - self.packet * FRAME;
        self.at = frame;
        unsafe { lib::opus_decoder_ctl!(self.d, RESET,) };
    }
    /// Ein Paket weiter. `false` am Ende
    pub fn more(&mut self, i: &Index, out: &mut Vec<[f32; 2]>) -> Result<bool> {
        let Some(p) = i.packets.get(self.packet).filter(|_| self.at < i.frames) else { return Ok(false) };
        self.packet += 1;
        let mut pcm = vec![0f32; 5760 * self.channels];
        let n = unsafe { lib::opus_decode_float(self.d, p.as_ptr(), p.len() as i32, pcm.as_mut_ptr(), 5760, 0) };
        ensure!(n >= 0, "Opus could not decode a packet ({n})");
        let (n, c) = (n as usize, self.channels);
        let from = self.drop.min(n);
        self.drop -= from;
        let to = n.min(from + i.frames - self.at);
        out.extend((from..to).map(|k| [pcm[k * c], pcm[k * c + c - 1]]));
        self.at += to - from;
        Ok(true)
    }
}
