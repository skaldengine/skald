//! Bilder lesen, wie Modelle sie mitbringen: PNG, JPEG, WebP, TGA, BMP und die für die Grafikkarte gepackten DDS und
//! KTX2 mit und ohne Basis. Es zählt der Inhalt, nicht der Name. Vom gepackten Bild gilt die größte Stufe.
mod blocks;
mod dds;
mod ktx;
#[cfg(test)]
mod tests;
use anyhow::{Context, Result, bail, ensure};
use image::{ImageFormat, ImageReader, Limits, RgbaImage};
use std::io::Cursor;

/// Größte Kante. Mehr legt auch keine Textur im Spiel ab
const EDGE: u32 = 16384;

/// Ein Bild auspacken. Der Name hilft nur bei TGA, das keinen eigenen Anfang hat
pub fn read(b: &[u8], name: &str) -> Result<RgbaImage> {
    let end = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if b.starts_with(b"DDS ") {
        return dds::read(b);
    }
    if b.starts_with(&ktx::MAGIC) {
        return ktx::read(b);
    }
    if b.starts_with(b"\xABKTX 11\xBB\r\n\x1A\n") {
        bail!("it is a KTX 1 file. Convert it to KTX2 or PNG");
    }
    if b.starts_with(b"8BPS") {
        bail!("it is a Photoshop file. Save it as PNG");
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") || b.starts_with(&[0x76, 0x2F, 0x31, 1]) {
        bail!("it is a TIFF or EXR file. Save it as PNG");
    }
    let mut r = ImageReader::new(Cursor::new(b)).with_guessed_format()?;
    if r.format().is_none() && end == "tga" {
        r.set_format(ImageFormat::Tga);
    }
    ensure!(r.format().is_some(), "it is none of PNG, JPEG, WebP, TGA, BMP, DDS and KTX2");
    let mut most = Limits::default();
    (most.max_image_width, most.max_image_height) = (Some(EDGE), Some(EDGE));
    // Ein Bild mit 16 Bit je Farbe in voller Größe
    most.max_alloc = Some(EDGE as u64 * EDGE as u64 * 8);
    r.limits(most);
    Ok(r.decode().context("it is damaged")?.into_rgba8())
}

/// Maße aus einer Datei gelten erst nach dieser Prüfung
fn size(w: u32, h: u32) -> Result<(usize, usize)> {
    ensure!(w > 0 && h > 0, "it has no pixels");
    ensure!(w <= EDGE && h <= EDGE, "it has {w} x {h} pixels, more than {EDGE} x {EDGE}. Save it smaller");
    Ok((w as usize, h as usize))
}
fn word(b: &[u8], at: usize) -> Result<u32> {
    let x = b.get(at..at + 4).context("it ends in the middle of the header")?;
    Ok(u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
}
