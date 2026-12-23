//! Bilder für 2D-Szenen: Farbe, Normalen und Leuchtendes eines Bogens mit allen kleineren Stufen. Auf die Karte kommen
//! sie, sobald ein Bild sie zeigt.
use std::sync::{
    LazyLock,
    atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(1);

pub struct Art {
    /// Unverwechselbar, solange das Programm läuft
    pub id: u64,
    pub name: String,
    pub size: [u32; 2],
    pub color: Levels,
    pub normal: Option<Levels>,
    pub glow: Option<Levels>,
}
/// Alle Stufen hintereinander, die feinste zuerst
pub struct Levels {
    pub px: Vec<u8>,
    pub offsets: Vec<u64>,
}
impl std::fmt::Debug for Art {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Art({} {:?})", self.name, self.size)
    }
}

/// sRGB in 8 Bit nach linear
static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    })
});
/// Linear von 0 bis 1 in 4096 Schritten nach sRGB in 8 Bit
static CODED: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let one = |c: f32| if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (0..=4096).map(|i| (one(i as f32 / 4096.0) * 255.0).round() as u8).collect()
});

impl Art {
    /// Farbe und Leuchtendes als sRGB mit Deckkraft, alle gleich groß
    pub fn new(name: &str, size: [u32; 2], color: &[u8], normal: Option<&[u8]>, glow: Option<&[u8]>) -> Self {
        let (id, name) = (NEXT.fetch_add(1, Ordering::Relaxed), name.to_string());
        let (color, glow) = (Levels::colors(size, color), glow.map(|g| Levels::colors(size, g)));
        Self { id, name, size, color, normal: normal.map(|n| Levels::plain(size, n)), glow }
    }
}
impl Levels {
    /// Farbe mal Deckkraft, in linearem Licht gemittelt
    fn colors(size: [u32; 2], px: &[u8]) -> Self {
        let first: Vec<[f32; 4]> = px
            .chunks_exact(4)
            .map(|p| {
                let a = p[3] as f32 / 255.0;
                [LINEAR[p[0] as usize] * a, LINEAR[p[1] as usize] * a, LINEAR[p[2] as usize] * a, a]
            })
            .collect();
        let code = |v: &[f32; 4]| {
            let c = |x: f32| CODED[(x.clamp(0.0, 1.0) * 4096.0).round() as usize];
            [c(v[0]), c(v[1]), c(v[2]), (v[3] * 255.0).round() as u8]
        };
        Self::build(size, first, code)
    }
    fn plain(size: [u32; 2], px: &[u8]) -> Self {
        let first = px.chunks_exact(4).map(|p| [0, 1, 2, 3].map(|i| p[i] as f32)).collect();
        Self::build(size, first, |v| v.map(|x| x.round() as u8))
    }
    fn build(mut s: [u32; 2], mut now: Vec<[f32; 4]>, code: impl Fn(&[f32; 4]) -> [u8; 4]) -> Self {
        let mut out = Self { px: Vec::with_capacity(now.len() * 6), offsets: vec![] };
        loop {
            out.offsets.push(out.px.len() as u64);
            now.iter().for_each(|v| out.px.extend(code(v)));
            if s[0].max(s[1]) <= 1 {
                return out;
            }
            let half = s.map(|v| (v / 2).max(1));
            let mut small = Vec::with_capacity((half[0] * half[1]) as usize);
            for y in 0..half[1] {
                for x in 0..half[0] {
                    let at = |dx: u32, dy: u32| {
                        now[((y * 2 + dy).min(s[1] - 1) * s[0] + (x * 2 + dx).min(s[0] - 1)) as usize]
                    };
                    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
                    small.push(std::array::from_fn(|k| (a[k] + b[k] + c[k] + d[k]) * 0.25));
                }
            }
            (s, now) = (half, small);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_points_do_not_darken_the_edge() {
        let a = Art::new("a", [2, 1], &[200, 100, 0, 255, 9, 9, 255, 0], None, None);
        assert_eq!(a.color.px[..4], [200, 100, 0, 255]);
        // Halb so viel Licht bei halber Deckkraft
        let (small, full) = (LINEAR[a.color.px[8] as usize], LINEAR[200]);
        assert!((small - full * 0.5).abs() < 0.01 && a.color.px[11] == 128);
    }
}
