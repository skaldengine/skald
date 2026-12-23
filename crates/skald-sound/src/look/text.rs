//! Winzige Schrift für die Achsen, 3 mal 5 Punkte je Zeichen.
use image::{Rgb, RgbImage};

/// Fünf Zeilen als Oktalziffern, oben zuerst
fn glyph(c: char) -> u16 {
    match c.to_ascii_uppercase() {
        '0' | 'O' => 0o75557,
        '1' => 0o26227,
        '2' => 0o71747,
        '3' => 0o71717,
        '4' => 0o55711,
        '5' | 'S' => 0o74717,
        '6' => 0o74757,
        '7' => 0o71122,
        '8' => 0o75757,
        '9' => 0o75717,
        'A' => 0o25755,
        'B' => 0o65656,
        'C' => 0o34443,
        'D' => 0o65556,
        'E' => 0o74647,
        'F' => 0o74644,
        'G' => 0o34553,
        'H' => 0o55755,
        'I' => 0o72227,
        'J' => 0o11152,
        'K' => 0o55655,
        'L' => 0o44447,
        'M' => 0o57755,
        'N' => 0o65555,
        'P' => 0o65644,
        'Q' => 0o25563,
        'R' => 0o65655,
        'T' => 0o72222,
        'U' => 0o55557,
        'V' => 0o55552,
        'W' => 0o55775,
        'X' => 0o55255,
        'Y' => 0o55222,
        'Z' => 0o71247,
        '-' => 0o00700,
        '.' => 0o00002,
        ',' => 0o00024,
        ':' => 0o02020,
        '/' => 0o11244,
        '%' => 0o51245,
        '+' => 0o02720,
        '_' => 0o00007,
        _ => 0,
    }
}
/// Schreibt nach rechts, doppelte Größe
pub fn write(img: &mut RgbImage, x: i32, y: i32, s: &str, c: [u8; 3]) {
    for (i, ch) in s.chars().enumerate() {
        let g = glyph(ch);
        for k in 0..60 {
            // Jeder Punkt vier Bildpunkte
            let (px, py) = (k % 6, k / 6);
            if g >> (14 - (py / 2 * 3 + px / 2)) & 1 == 1 {
                let (a, b) = (x + i as i32 * 8 + px, y + py);
                if a >= 0 && b >= 0 && (a as u32) < img.width() && (b as u32) < img.height() {
                    img.put_pixel(a as u32, b as u32, Rgb(c));
                }
            }
        }
    }
}
pub fn width(s: &str) -> i32 {
    s.chars().count() as i32 * 8 - 2
}
