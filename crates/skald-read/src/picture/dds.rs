//! DDS: Kopf mit alter Kennung (`DXT5`, `ATI2`, Masken) oder mit neuer Nummer (`DX10`), danach die Stufen.
use super::blocks::{BGRA, BGRX, Code, GREY, RGBA, TWO};
use super::{size, word};
use anyhow::{Result, bail, ensure};
use image::RgbaImage;

pub fn read(b: &[u8]) -> Result<RgbaImage> {
    ensure!(word(b, 4)? == 124, "the DDS header is damaged");
    let (w, h) = size(word(b, 16)?, word(b, 12)?)?;
    let caps = word(b, 112)?;
    ensure!(caps & 0x200 == 0, "it is a cube map. A material needs a flat picture");
    ensure!(caps & 0x20_0000 == 0, "it is a volume. A material needs a flat picture");
    let four = b.get(84..88).unwrap_or_default();
    let (code, start) =
        if word(b, 80)? & 4 != 0 && four == b"DX10" { (new(word(b, 128)?)?, 148) } else { (old(b)?, 128) };
    code.unpack(w, h, b.get(start..).unwrap_or_default())
}
/// Nummer aus der Liste der Formate von DirectX
fn new(n: u32) -> Result<Code> {
    Ok(match n {
        27..=29 => RGBA,
        49 => TWO,
        61 => GREY,
        70..=72 => Code::Bc1,
        73..=75 => Code::Bc2,
        76..=78 => Code::Bc3,
        79 | 80 => Code::Bc4(false),
        81 => Code::Bc4(true),
        82 | 83 => Code::Bc5(false),
        84 => Code::Bc5(true),
        87 | 90 | 91 => BGRA,
        88 | 92 | 93 => BGRX,
        94..=96 => bail!("it holds light values (BC6H), not a colour. Save it as PNG"),
        97..=99 => Code::Bc7,
        _ => bail!("its DDS format {n} is not supported. Save it as BC1, BC3, BC5, BC7 or as PNG"),
    })
}
fn old(b: &[u8]) -> Result<Code> {
    let (flags, bits) = (word(b, 80)?, word(b, 88)?);
    if flags & 4 != 0 {
        return Ok(match &b[84..88] {
            b"DXT1" => Code::Bc1,
            b"DXT2" | b"DXT3" => Code::Bc2,
            b"DXT4" | b"DXT5" => Code::Bc3,
            b"ATI1" | b"BC4U" => Code::Bc4(false),
            b"BC4S" => Code::Bc4(true),
            b"ATI2" | b"BC5U" => Code::Bc5(false),
            b"BC5S" => Code::Bc5(true),
            x => {
                bail!("its DDS format '{}' is not supported. Save it as BC1, BC3, BC5, BC7 or as PNG", x.escape_ascii())
            }
        });
    }
    let odd = "its DDS pixels are packed in an unusual way. Save it as PNG";
    ensure!(matches!(bits, 8 | 16 | 24 | 32), odd);
    let step = bits as usize / 8;
    // Eine Maske gilt, wenn sie genau ein Byte des Bildpunkts trifft
    let byte = |at: usize| -> Result<Option<usize>> {
        let m = word(b, at)?;
        let i = (0..step).find(|i| m == 0xFFu32 << (8 * i));
        ensure!(m == 0 || i.is_some(), odd);
        Ok(i)
    };
    let alpha = if flags & 1 != 0 { byte(104)? } else { None };
    let red = byte(92)?;
    ensure!(red.is_some(), odd);
    // Helligkeit: Ein Byte steht für alle drei Farben
    let from = if flags & 0x2_0000 != 0 { [red, red, red, alpha] } else { [red, byte(96)?, byte(100)?, alpha] };
    ensure!(from[1].is_some(), odd);
    Ok(if step == 1 { GREY } else { Code::Plain(step, from) })
}
