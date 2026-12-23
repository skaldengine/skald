//! KTX2: Blöcke der Grafikkarte, lose oder mit Zstandard gepackt, und Basis Universal (ETC1S, UASTC).
use super::blocks::{BGRA, Code, GREY, RGBA, TWO};
use super::{size, word};
use anyhow::{Context, Result, bail, ensure};
use basisu::{DecodeFlags, TargetFormat, Transcoder};
use image::RgbaImage;

pub const MAGIC: [u8; 12] = *b"\xABKTX 20\xBB\r\n\x1A\n";

pub fn read(b: &[u8]) -> Result<RgbaImage> {
    let (w, h) = size(word(b, 20)?, word(b, 24)?)?;
    ensure!(word(b, 28)? == 0, "it is a volume. A material needs a flat picture");
    ensure!(word(b, 36)? <= 1, "it is a cube map. A material needs a flat picture");
    let Some(code) = code(word(b, 12)?) else { return basis(b, w, h) };
    let long = |at: usize| Ok::<_, anyhow::Error>(word(b, at)? as usize | (word(b, at + 4)? as usize) << 32);
    let (from, len, full) = (long(80)?, long(88)?, long(96)?);
    let data = from.checked_add(len).and_then(|to| b.get(from..to)).context("it is cut off")?;
    match word(b, 44)? {
        0 => code.unpack(w, h, data),
        2 => {
            // Mehrere Lagen stehen hintereinander, die erste gilt. Mehr als das braucht niemand auszupacken
            ensure!(full <= 1 << 30, "one of its levels claims to have {full} bytes");
            let data = zstd::bulk::decompress(data, full).context("its Zstandard data is damaged")?;
            code.unpack(w, h, &data)
        }
        n => bail!("its KTX2 compression {n} is not supported. Save it with Zstandard or without"),
    }
}
/// Nummer aus der Liste der Formate von Vulkan
fn code(n: u32) -> Option<Code> {
    Some(match n {
        9 | 15 => GREY,
        16 => TWO,
        23 | 29 => Code::Plain(3, [Some(0), Some(1), Some(2), None]),
        37 | 43 => RGBA,
        44 | 50 => BGRA,
        131..=134 => Code::Bc1,
        135 | 136 => Code::Bc2,
        137 | 138 => Code::Bc3,
        139 => Code::Bc4(false),
        140 => Code::Bc4(true),
        141 => Code::Bc5(false),
        142 => Code::Bc5(true),
        145 | 146 => Code::Bc7,
        _ => return None,
    })
}
fn basis(b: &[u8], w: usize, h: usize) -> Result<RgbaImage> {
    let n = word(b, 12)?;
    let Ok(t) = Transcoder::new(b) else {
        ensure!(n == 0, "its KTX2 format {n} is not supported. Save it as Basis (ETC1S, UASTC), BC7 or as PNG");
        bail!("its Basis data is damaged");
    };
    ensure!(!t.is_video(), "it is a film. A material needs a single picture");
    ensure!(t.supports(TargetFormat::Rgba32), "it holds light values, not a colour. Save it as PNG");
    ensure!(t.base_dimensions() == (w as u32, h as u32), "its header contradicts itself");
    let p = t
        .transcode(0, TargetFormat::Rgba32, DecodeFlags::NONE)
        .map_err(|e| anyhow::anyhow!("its Basis data is damaged ({e:?})"))?;
    RgbaImage::from_raw(w as u32, h as u32, p).context("the size of the picture does not fit its data")
}
