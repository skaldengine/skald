//! Prüft jedes Bildformat an winzigen, im Speicher gebauten Dateien, auch an abgeschnittenen.
use super::*;
use image::{DynamicImage, Rgba};

fn dds(w: u32, h: u32, flags: u32, four: &[u8; 4], masks: [u32; 5], data: &[u8]) -> Vec<u8> {
    let mut head = [0u32; 32];
    (head[1], head[3], head[4]) = (124, h, w);
    (head[19], head[20], head[21]) = (32, flags, u32::from_le_bytes(*four));
    head[22..27].copy_from_slice(&masks);
    let mut b: Vec<u8> = head.iter().flat_map(|x| x.to_le_bytes()).collect();
    b[..4].copy_from_slice(b"DDS ");
    b.extend(data);
    b
}
/// KTX2 mit einer Stufe. `kind` ist das Farbmodell der Beschreibung
fn ktx(format: u32, w: u32, h: u32, pack: u32, kind: u8, data: &[u8], full: usize) -> Vec<u8> {
    let mut b = ktx::MAGIC.to_vec();
    let mut put = |x: &[u32]| b.extend(x.iter().flat_map(|x| x.to_le_bytes()));
    put(&[format, 1, w, h, 0, 0, 1, 1, pack, 104, 44, 0, 0, 0, 0, 0, 0]);
    put(&[148, 0, data.len() as u32, 0, full as u32, 0]);
    // Beschreibung: Länge, Kopf, Farbmodell und sRGB, Blockmaß, Ebenen, erster Kanal mit Deckung
    put(&[44, 0, 2 | 40 << 16, kind as u32 | 1 << 8 | 2 << 16, 3 | 3 << 8, 16, 0, 127 << 16 | 3 << 24, 0, 0, u32::MAX]);
    b.extend(data);
    b
}
/// Rot und Schwarz, die obere Zeile rot
const RED: [u8; 8] = [0x00, 0xF8, 0, 0, 0, 0x55, 0x55, 0x55];

#[test]
fn ordinary_pictures() {
    let i = DynamicImage::ImageRgba8(RgbaImage::from_fn(3, 2, |x, y| Rgba([x as u8 * 80, y as u8 * 90, 7, 255])));
    for (f, name) in [
        (ImageFormat::Png, "a.png"),
        (ImageFormat::WebP, "a.webp"),
        (ImageFormat::Bmp, "a"),
        (ImageFormat::Tga, "Wall.TGA"),
    ] {
        let mut b = Cursor::new(vec![]);
        i.write_to(&mut b, f).unwrap();
        let b = b.into_inner();
        assert_eq!(read(&b, name).unwrap(), i.to_rgba8(), "{name}");
        assert!(read(&b[..b.len() / 2], name).is_err(), "{name}");
    }
    for (b, says) in [("8BPS", "Photoshop"), ("II*\0", "TIFF"), ("hello", "none of"), ("", "none of")] {
        assert!(format!("{:#}", read(b.as_bytes(), "a.png").unwrap_err()).contains(says), "{says}");
    }
}
#[test]
fn dds_blocks_and_masks() {
    // Sechs mal vier: Der zweite Block ragt über den Rand
    let b = dds(6, 4, 4, b"DXT1", [0; 5], &[RED, RED].concat());
    let i = read(&b, "").unwrap();
    assert_eq!(i.dimensions(), (6, 4));
    for x in 0..6 {
        assert_eq!((i.get_pixel(x, 0).0, i.get_pixel(x, 3).0), ([255, 0, 0, 255], [0, 0, 0, 255]), "{x}");
    }
    for n in 0..b.len() {
        assert!(read(&b[..n], "").is_err(), "{n} bytes");
    }
    // Eine gerade Normale: 128 und 128, die dritte Richtung zeigt nach außen
    let flat = [128, 128, 0, 0, 0, 0, 0, 0, 128, 128, 0, 0, 0, 0, 0, 0];
    assert_eq!(read(&dds(4, 4, 4, b"ATI2", [0; 5], &flat), "").unwrap().get_pixel(1, 1).0, [128, 128, 255, 255]);
    let masks = [32, 0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000];
    let i = read(&dds(1, 1, 0x41, &[0; 4], masks, &[3, 2, 1, 9]), "").unwrap();
    assert_eq!(i.get_pixel(0, 0).0, [1, 2, 3, 9]);
    let i = read(&dds(1, 1, 0x2_0000, &[0; 4], [8, 0xFF, 0, 0, 0], &[77]), "").unwrap();
    assert_eq!(i.get_pixel(0, 0).0, [77, 77, 77, 255]);
}
#[test]
fn dds_with_a_number() {
    let new = |n: u32, data: &[u8]| {
        let head = [n, 3, 0, 1, 0].iter().flat_map(|x: &u32| x.to_le_bytes()).collect::<Vec<_>>();
        read(&dds(4, 4, 4, b"DX10", [0; 5], &[&head[..], data].concat()), "")
    };
    assert_eq!(new(71, &RED).unwrap().get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(new(98, &[0x20; 16]).unwrap().dimensions(), (4, 4));
    assert!(new(98, &[0x20; 15]).is_err());
    assert!(new(95, &[0; 16]).unwrap_err().to_string().contains("BC6H"));
    assert!(new(2, &[0; 16]).unwrap_err().to_string().contains("format 2"));
}
#[test]
fn ktx_loose_packed_and_basis() {
    let loose = ktx(131, 4, 4, 0, 128, &RED, 8);
    assert_eq!(read(&loose, "").unwrap().get_pixel(3, 0).0, [255, 0, 0, 255]);
    let small = zstd::bulk::compress(&RED, 3).unwrap();
    assert_eq!(read(&ktx(131, 4, 4, 2, 128, &small, 8), "").unwrap(), read(&loose, "").unwrap());
    // UASTC mit einer einzigen Farbe: Kennung in fünf Bits, dann viermal acht Bits
    let one = 0x17 | 200u128 << 5 | 100 << 13 | 50 << 21 | 255 << 29;
    let b = ktx(0, 4, 4, 0, 166, &one.to_le_bytes(), 16);
    assert_eq!(read(&b, "").unwrap().get_pixel(2, 2).0, [200, 100, 50, 255]);
    for b in [&loose, &b] {
        for n in 0..b.len() {
            assert!(read(&b[..n], "").is_err(), "{n} bytes");
        }
    }
}
#[test]
fn false_sizes_do_not_allocate() {
    let e = read(&dds(1 << 20, 4, 4, b"DXT1", [0; 5], &RED), "").unwrap_err().to_string();
    assert!(e.contains("more than 16384"), "{e}");
    assert!(read(&dds(0, 4, 4, b"DXT1", [0; 5], &RED), "").is_err());
    assert!(read(&ktx(131, 16384, 16384, 0, 128, &RED, 8), "").unwrap_err().to_string().contains("cut off"));
    assert!(read(&ktx(131, 4, 4, 2, 128, &RED, usize::MAX >> 33), "").is_err());
}
