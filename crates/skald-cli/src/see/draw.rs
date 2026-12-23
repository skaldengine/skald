//! Striche, Flächen und kleine Schrift in ein fertiges Bild malen: für Befunde und Zeitleisten.
use crate::engine::Img;

pub type Color = [u8; 3];
/// Drei mal fünf Punkte je Zeichen, zeilenweise von oben links: 0–9, A–Z
const FONT: [u16; 36] = [
    0x7b6f, 0x2c97, 0x73e7, 0x73cf, 0x5bc9, 0x79cf, 0x79ef, 0x7249, 0x7bef, 0x7bcf, 0x2bed, 0x6bae, 0x3923, 0x6b6e,
    0x79a7, 0x79a4, 0x396b, 0x5bed, 0x7497, 0x126a, 0x5bad, 0x4927, 0x5fed, 0x6b6d, 0x2b6a, 0x6ba4, 0x2b73, 0x6bad,
    0x388e, 0x7492, 0x5b6f, 0x5b6a, 0x5bfd, 0x5aad, 0x5a92, 0x72a7,
];

pub fn rect(i: &mut Img, [x0, y0, x1, y1]: [i32; 4], c: Color) {
    for y in y0.max(0)..=y1.min(i.h as i32 - 1) {
        for x in x0.max(0)..=x1.min(i.w as i32 - 1) {
            let k = ((y as u32 * i.w + x as u32) * 4) as usize;
            i.px[k..k + 3].copy_from_slice(&c);
        }
    }
}
/// Rahmen, zwei Punkte breit
pub fn frame(i: &mut Img, [x0, y0, x1, y1]: [i32; 4], c: Color) {
    for r in [[x0, y0, x1, y0 + 1], [x0, y1 - 1, x1, y1], [x0, y0, x0 + 1, y1], [x1 - 1, y0, x1, y1]] {
        rect(i, r, c);
    }
}
/// Breite eines Textes, dessen Punkte `s` groß sind
pub fn width(t: &str, s: i32) -> i32 {
    t.chars().map(|c| if c == '.' { 2 } else { 4 }).sum::<i32>() * s - s
}
/// Ziffern, Buchstaben, Punkt, Strich. Kleines wird groß, alles andere bleibt Lücke
pub fn text(i: &mut Img, x: i32, y: i32, s: i32, t: &str, c: Color) {
    let mut x = x;
    for ch in t.to_uppercase().chars() {
        let bits = match ch {
            '0'..='9' => FONT[ch as usize - 48],
            'A'..='Z' => FONT[ch as usize - 55],
            '-' => 0x01c0,
            '_' => 0x0007,
            '.' => {
                rect(i, [x, y + 4 * s, x + s - 1, y + 5 * s - 1], c);
                x += 2 * s;
                continue;
            }
            _ => 0,
        };
        for k in (0..15).filter(|k| bits >> (14 - k) & 1 == 1) {
            let (u, v) = (x + k % 3 * s, y + k / 3 * s);
            rect(i, [u, v, u + s - 1, v + s - 1], c);
        }
        x += 4 * s;
    }
}
/// Text auf dunklem Kasten
pub fn tag(i: &mut Img, x: i32, y: i32, s: i32, t: &str, c: Color) {
    rect(i, [x, y, x + width(t, s) + 2 * s - 1, y + 7 * s - 1], [10, 10, 12]);
    text(i, x + s, y + s, s, t, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters_stay_inside_their_width() {
        let mut i = Img { w: 80, h: 10, px: vec![0; 3200] };
        text(&mut i, 0, 0, 1, "HELD 0.5", [255; 3]);
        let last = (0..80).rev().find(|x| (0..10).any(|y| i.px[((y * 80 + x) * 4) as usize] > 0)).unwrap();
        assert_eq!(last as i32 + 1, width("HELD 0.5", 1));
    }
}
