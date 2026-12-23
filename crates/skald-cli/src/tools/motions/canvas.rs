//! Eine kleine Leinwand ohne Grafikkarte: weiche Striche, Punkte, winzige Schrift.
use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use std::path::Path;

pub type Color = [u8; 3];
pub struct Canvas(pub RgbImage);

/// Ziffern und Buchstaben in 3 × 5 Punkten, zeilenweise von oben links
const FONT: [(char, u16); 43] = [
    ('0', 0o75557),
    ('1', 0o26227),
    ('2', 0o71747),
    ('3', 0o71317),
    ('4', 0o55711),
    ('5', 0o74717),
    ('6', 0o74757),
    ('7', 0o71122),
    ('8', 0o75757),
    ('9', 0o75717),
    ('a', 0o25755),
    ('b', 0o65656),
    ('c', 0o34443),
    ('d', 0o65556),
    ('e', 0o74647),
    ('f', 0o74644),
    ('g', 0o34553),
    ('h', 0o55755),
    ('i', 0o72227),
    ('j', 0o11152),
    ('k', 0o55655),
    ('l', 0o44447),
    ('m', 0o57755),
    ('n', 0o65555),
    ('o', 0o25552),
    ('p', 0o65644),
    ('q', 0o25563),
    ('r', 0o65655),
    ('s', 0o34216),
    ('t', 0o72222),
    ('u', 0o55557),
    ('v', 0o55552),
    ('w', 0o55775),
    ('x', 0o55255),
    ('y', 0o55222),
    ('z', 0o71247),
    ('_', 0o00007),
    ('-', 0o00700),
    ('.', 0o00002),
    ('/', 0o11244),
    (':', 0o02020),
    ('+', 0o02720),
    ('%', 0o51245),
];

impl Canvas {
    pub fn new(w: u32, h: u32, c: Color) -> Self {
        Self(RgbImage::from_pixel(w, h, Rgb(c)))
    }
    fn mix(&mut self, x: i32, y: i32, c: Color, a: f32) {
        if x < 0 || y < 0 || x >= self.0.width() as i32 || y >= self.0.height() as i32 {
            return;
        }
        let p = self.0.get_pixel_mut(x as u32, y as u32);
        for (o, c) in p.0.iter_mut().zip(c) {
            *o = (*o as f32 + (c as f32 - *o as f32) * a.clamp(0.0, 1.0)) as u8;
        }
    }
    /// Strich mit runden Enden, `r`: halbe Breite
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: Color) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).max(1e-6);
        let lo = |k: usize| (a[k].min(b[k]) - r - 1.0) as i32;
        let hi = |k: usize| (a[k].max(b[k]) + r + 2.0) as i32;
        for y in lo(1).max(0)..=hi(1).min(self.0.height() as i32) {
            for x in lo(0).max(0)..=hi(0).min(self.0.width() as i32) {
                let (px, py) = (x as f32 - a[0], y as f32 - a[1]);
                let t = ((px * dx + py * dy) / l).clamp(0.0, 1.0);
                let d = (px - dx * t).hypot(py - dy * t);
                self.mix(x, y, c, r + 0.5 - d);
            }
        }
    }
    pub fn dot(&mut self, a: [f32; 2], r: f32, c: Color) {
        self.line(a, a, r, c);
    }
    pub fn rect(&mut self, a: [f32; 2], b: [f32; 2], c: Color) {
        for y in a[1] as i32..b[1] as i32 {
            for x in a[0] as i32..b[0] as i32 {
                self.mix(x, y, c, 1.0);
            }
        }
    }
    pub fn text(&mut self, at: [f32; 2], s: &str, k: i32, c: Color) {
        for (i, ch) in s.chars().enumerate() {
            let Some((_, bits)) = FONT.iter().find(|f| f.0 == ch.to_ascii_lowercase()) else { continue };
            for b in 0..15 {
                if bits >> (14 - b) & 1 == 1 {
                    let (x, y) = (at[0] as i32 + (i as i32 * 4 + b % 3) * k, at[1] as i32 + b / 3 * k);
                    self.rect([x as f32, y as f32], [(x + k) as f32, (y + k) as f32], c);
                }
            }
        }
    }
    pub fn save(&self, p: &Path) -> Result<()> {
        std::fs::create_dir_all(p.parent().unwrap_or(Path::new(".")))?;
        self.0.save(p).with_context(|| format!("could not write {}", p.display()))
    }
}
