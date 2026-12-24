//! Nebel über einer Karte: verdeckt, was noch niemand gesehen hat. Jeder Buchstabe einer Zeile steht für vier Felder.
use super::Charts;
use anyhow::{Context, Result, ensure};
use skald_render::Sheet;
use std::sync::Arc;

/// So viele Punkte je Feld: Der Rand des Nebels soll weich sein und keine Treppe
const FINE: usize = 4;

/// Den Nebel neu malen. `rows`: je Zeile Sechzehnerziffern, jedes gesetzte Bit ist ein aufgedecktes Feld
pub fn fog(all: &mut Charts, name: &str, rows: &[String], color: [f32; 4]) -> Result<()> {
    let high = rows.len();
    let wide = rows.first().map_or(0, |r| r.len() * 4);
    ensure!(wide > 0 && wide <= 512 && high <= 512, "the fog of a map has 4 to 512 fields in each direction");
    let mut seen = Vec::with_capacity(wide * high);
    for r in rows {
        ensure!(r.len() * 4 == wide, "all rows of the fog need the same length");
        for c in r.chars() {
            let v = c.to_digit(16).context("the fog of a map consists of hexadecimal digits")?;
            seen.extend((0..4).map(|b| if v >> (3 - b) & 1 == 1 { 1.0f32 } else { 0.0 }));
        }
    }
    let px = paint(&soften(&seen, wide, high), wide, high, color);
    let size = [(wide * FINE) as u32, (high * FINE) as u32];
    // Dasselbe Bild behalten, dann geht nur sein Inhalt noch einmal auf die Karte
    let sheet = match all.get(name) {
        Some(s) if s.size == size => s.clone(),
        _ => {
            let s = Arc::new(Sheet::empty(size, 4));
            all.insert(name.into(), s.clone());
            s
        }
    };
    sheet.put([0, 0, size[0], size[1]], &px);
    Ok(())
}
/// Jedes Feld nimmt etwas von seinen Nachbarn an
fn soften(v: &[f32], wide: usize, high: usize) -> Vec<f32> {
    let at =
        |x: isize, y: isize| v[y.clamp(0, high as isize - 1) as usize * wide + x.clamp(0, wide as isize - 1) as usize];
    let one = |i: usize| {
        let (x, y) = ((i % wide) as isize, (i / wide) as isize);
        let near = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1);
        let far = at(x - 1, y - 1) + at(x + 1, y - 1) + at(x - 1, y + 1) + at(x + 1, y + 1);
        at(x, y) * 0.36 + near * 0.11 + far * 0.05
    };
    (0..v.len()).map(one).collect()
}
/// Wolkiges Rauschen, das sich nirgends wiederholt
fn cloud(x: f32, y: f32) -> f32 {
    let hash = |x: i32, y: i32| {
        let h = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
        let h = (h ^ (h >> 15)).wrapping_mul(0xc2b2_ae35);
        ((h >> 13) & 0xffff) as f32 / 65535.0
    };
    let (ix, iy) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(x - ix), ease(y - iy));
    let (a, b) = (ix as i32, iy as i32);
    let row = |y: i32| hash(a, y) + (hash(a + 1, y) - hash(a, y)) * fx;
    row(b) + (row(b + 1) - row(b)) * fy
}
fn paint(v: &[f32], wide: usize, high: usize, c: [f32; 4]) -> Vec<u8> {
    let (w, h) = (wide * FINE, high * FINE);
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            // Zwischen den Mitten der Felder
            let (fx, fy) = ((x as f32 + 0.5) / FINE as f32 - 0.5, (y as f32 + 0.5) / FINE as f32 - 0.5);
            let (x0, y0) = (fx.max(0.0) as usize, fy.max(0.0) as usize);
            let (x1, y1) = ((x0 + 1).min(wide - 1), (y0 + 1).min(high - 1));
            let (tx, ty) = ((fx - x0 as f32).clamp(0.0, 1.0), (fy - y0 as f32).clamp(0.0, 1.0));
            let row = |y: usize| v[y * wide + x0] + (v[y * wide + x1] - v[y * wide + x0]) * tx;
            let seen = row(y0) + (row(y1) - row(y0)) * ty;
            let (cx, cy) = (x as f32 * 0.06, y as f32 * 0.06);
            let n = cloud(cx, cy) * 0.65 + cloud(cx * 2.7 + 9.0, cy * 2.7) * 0.35;
            // Die Wolken fransen den Rand aus
            let k = (seen * 1.7 - 0.35 + (n - 0.5) * 0.5).clamp(0.0, 1.0);
            let shade = 0.82 + n * 0.36;
            px.extend(
                [c[0] * shade, c[1] * shade, c[2] * shade, c[3] * (1.0 - k)].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8),
            );
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_seen_is_clear_and_the_rest_is_not() {
        let mut all = Charts::new();
        let rows = |t: &str| vec![t.to_string(); 8];
        fog(&mut all, "a", &rows("ff00"), [0.5, 0.5, 0.5, 1.0]).unwrap();
        let s = all["a"].clone();
        let alpha = |x: usize| s.lock().px[(16 * 64 + x) * 4 + 3];
        assert_eq!((alpha(8), alpha(60)), (0, 255));
        // Beim nächsten Mal ist es dasselbe Bild
        fog(&mut all, "a", &rows("ffff"), [0.5, 0.5, 0.5, 1.0]).unwrap();
        assert_eq!((all["a"].id, alpha(60)), (s.id, 0));
        assert!(fog(&mut all, "a", &["f0".into(), "f".into()], [0.0; 4]).is_err());
        assert!(fog(&mut all, "a", &["zz".into()], [0.0; 4]).is_err());
    }
}
