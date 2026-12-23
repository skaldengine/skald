//! WAV lesen und schreiben.
use crate::RATE;
use anyhow::{Context, Result, bail, ensure};

/// Wo die Töne liegen und wie sie geschrieben sind
pub struct Layout {
    pub channels: usize,
    pub rate: u32,
    bits: usize,
    float: bool,
    start: usize,
    len: usize,
}
impl Layout {
    fn frame(&self) -> usize {
        self.channels * self.bits / 8
    }
    pub fn frames(&self) -> usize {
        self.len / self.frame()
    }
    /// Eine Stelle, links und rechts. Aus Einkanal wird beides
    pub fn at(&self, b: &[u8], i: usize) -> [f32; 2] {
        let o = self.start + i * self.frame();
        [0, 1.min(self.channels - 1)].map(|c| {
            let k = o + c * self.bits / 8;
            let b = &b[k..k + self.bits / 8];
            match (self.bits, self.float) {
                (8, _) => (b[0] as f32 - 128.0) / 128.0,
                (16, _) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0,
                (24, _) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8388607.0,
                (32, false) => i32::from_le_bytes(b.try_into().unwrap()) as f32 / 2147483647.0,
                (32, true) => f32::from_le_bytes(b.try_into().unwrap()),
                _ => f64::from_le_bytes(b.try_into().unwrap()) as f32,
            }
        })
    }
}
pub fn parse(b: &[u8]) -> Result<Layout> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let (mut i, mut fmt) = (12, None);
    while let (Some(id), Some(n)) = (b.get(i..i + 4), u32_at(i + 4)) {
        let (at, n) = (i + 8, n as usize);
        match id {
            b"fmt " => fmt = Some(at),
            b"data" => {
                let f = fmt.context("the WAV file has no 'fmt ' part")?;
                let short = "the WAV file ends too early";
                let mut tag = u16_at(f).context(short)?;
                if tag == 0xFFFE {
                    tag = u16_at(f + 24).context(short)?;
                }
                let (channels, rate) = (u16_at(f + 2).context(short)? as usize, u32_at(f + 4).context(short)?);
                let bits = u16_at(f + 14).context(short)? as usize;
                ensure!(channels > 0, "the WAV file has no channels");
                match (tag, bits) {
                    (1, 8 | 16 | 24 | 32) | (3, 32 | 64) => {}
                    _ => bail!("WAV with format {tag} and {bits} bits cannot be read, save it as 16 bit PCM"),
                }
                let len = n.min(b.len() - at);
                return Ok(Layout { channels, rate, bits, float: tag == 3, start: at, len });
            }
            _ => {}
        }
        i = at + n + (n & 1);
    }
    bail!("the WAV file has no 'data' part")
}
/// 16 Bit, 48 kHz, einer oder zwei Kanäle
pub fn write(x: &[[f32; 2]], channels: usize) -> Vec<u8> {
    let all: Vec<f32> = x.iter().flat_map(|x| x[..channels].to_vec()).collect();
    pack(&all, channels)
}
/// Beliebig viele Kanäle, immer abwechselnd, in eine Datei
pub fn save(to: &std::path::Path, x: &[f32], channels: usize) -> Result<()> {
    std::fs::write(to, pack(x, channels)).with_context(|| to.display().to_string())
}
fn pack(x: &[f32], channels: usize) -> Vec<u8> {
    let n = (x.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend((channels as u16).to_le_bytes());
    b.extend(RATE.to_le_bytes());
    b.extend((RATE * channels as u32 * 2).to_le_bytes());
    b.extend((channels as u16 * 2).to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for x in x {
        b.extend(((x * 32767.0).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes());
    }
    b
}
