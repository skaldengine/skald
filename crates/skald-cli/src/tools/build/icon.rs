//! Eigenes Symbol eines Spiels: aus einem Bild eine .ico-Datei in allen Größen, die Windows zeigt.
use anyhow::{Context, Result, ensure};
use image::{ImageFormat, imageops::FilterType};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

const SIZES: [u32; 8] = [16, 24, 32, 40, 48, 64, 128, 256];

/// Bild `picture` aus dem Ordner des Spiels. Rückgabe: die fertige Datei
pub fn make(root: &Path, game: &Path, picture: &str) -> Result<PathBuf> {
    let p = game.join(picture);
    let img = image::open(&p).with_context(|| format!("[build] icon: {} cannot be read", p.display()))?;
    let (w, h) = (img.width(), img.height());
    ensure!(w == h && w >= 256, "[build] icon: {picture} has {w}×{h} pixels, it has to be square and at least 256×256");
    let mut all = vec![];
    for s in SIZES {
        let mut b = Cursor::new(vec![]);
        img.resize_exact(s, s, FilterType::Lanczos3).to_rgba8().write_to(&mut b, ImageFormat::Png)?;
        all.push(b.into_inner());
    }
    let out = root.join("target/spiel/icon.ico");
    std::fs::create_dir_all(out.parent().unwrap())?;
    std::fs::write(&out, file(&all))?;
    Ok(out)
}
fn file(all: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0, 0, 1, 0, all.len() as u8, 0];
    let mut at = out.len() + all.len() * 16;
    for (s, b) in SIZES.iter().zip(all) {
        // 256 steht als 0 da
        out.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((b.len() as u32).to_le_bytes());
        out.extend((at as u32).to_le_bytes());
        at += b.len();
    }
    all.iter().for_each(|b| out.extend(b));
    out
}

#[test]
fn the_directory_points_at_the_pictures() {
    let all: Vec<Vec<u8>> = SIZES.iter().map(|s| vec![*s as u8; 5]).collect();
    let f = file(&all);
    let last = 6 + 7 * 16;
    let at = u32::from_le_bytes(f[last + 12..last + 16].try_into().unwrap()) as usize;
    assert_eq!((f[last], at + 5), (0, f.len()));
}
