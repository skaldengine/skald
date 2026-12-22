//! Zwei Bilder vergleichen: wie viel hat sich geändert und wo.
use super::Img;

/// Kantenlänge der Felder, über die gemittelt wird, damit Bildrauschen nicht zählt
const CELL: u32 = 8;

impl Img {
    /// Unterschied: Anteil geänderter Fläche (0..1), stärkste Stelle als Rechteck, Karte.
    pub fn diff(&self, b: &Img) -> (f32, Option<[u32; 4]>, Img) {
        let k = CELL;
        let (cw, ch) = (self.w.min(b.w) / k, self.h.min(b.h) / k);
        let mut map = self.px.clone();
        let (mut n, mut bx) = (0u32, [u32::MAX, u32::MAX, 0, 0]);
        for cy in 0..ch {
            for cx in 0..cw {
                let v = self.cell(b, cx, cy);
                let hit = v > 5.0;
                if hit {
                    n += 1;
                    bx = [bx[0].min(cx * k), bx[1].min(cy * k), bx[2].max((cx + 1) * k), bx[3].max((cy + 1) * k)];
                }
                self.mark(&mut map, cx, cy, v, hit);
            }
        }
        (n as f32 / (cw * ch).max(1) as f32, (n > 0).then_some(bx), Img { w: self.w, h: self.h, px: map })
    }
    /// Größter Unterschied der gemittelten Farbkanäle in einem Feld
    fn cell(&self, b: &Img, cx: u32, cy: u32) -> f32 {
        let k = CELL;
        let mut d = [0i32; 3];
        for y in 0..k {
            for x in 0..k {
                let at = |w: u32| (((cy * k + y) * w + cx * k + x) * 4) as usize;
                let (o, q) = (at(self.w), at(b.w));
                (0..3).for_each(|c| d[c] += b.px[q + c] as i32 - self.px[o + c] as i32);
            }
        }
        d.iter().map(|v| v.abs()).max().unwrap() as f32 / (k * k) as f32
    }
    /// Feld in der Karte: dunkles Graubild, Geändertes leuchtet orange
    fn mark(&self, map: &mut [u8], cx: u32, cy: u32, v: f32, hit: bool) {
        let k = CELL;
        let t = (v / 48.0).min(1.0);
        for y in 0..k {
            for x in 0..k {
                let o = (((cy * k + y) * self.w + cx * k + x) * 4) as usize;
                let g = (map[o] as f32 * 0.3 + map[o + 1] as f32 * 0.6 + map[o + 2] as f32 * 0.1) * 0.35;
                let c = if hit { [g + 255.0 * t.sqrt(), g + 150.0 * t, g] } else { [g, g, g] };
                (0..3).for_each(|i| map[o + i] = c[i].min(255.0) as u8);
            }
        }
    }
}
