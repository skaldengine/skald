//! Alle Kacheln haben dieselben Dreiecke: 8 × 8 Häufchen aus 7 × 7 Feldern, dazu ein Saum nach unten, der Haarrisse zu
//! den Nachbarn verdeckt. Nur wo eine Höhle beginnt, fehlen einige.
use super::{QUADS, SIDE};

/// Punkte des Saums: jede Kante einmal
pub const SKIRT: usize = SIDE * 4;
/// Felder je Häufchen und Kante
const PACK: usize = 7;

#[derive(Clone, Debug, Default)]
pub struct Topology {
    /// Je Häufchen: erster Eintrag und Zahl in `verts`, erstes Dreieck und Zahl in `tris`
    pub clusters: Vec<[u32; 4]>,
    pub verts: Vec<u32>,
    /// Drei Nummern innerhalb des Häufchens
    pub tris: Vec<[u8; 3]>,
    /// So viele Häufchen vom Anfang sind Boden, der Rest ist Saum
    pub ground: usize,
}
/// Von oben gesehen gegen den Uhrzeiger, die Vorderseite zeigt nach oben
fn quad(a: u8, b: u8, c: u8, d: u8) -> [[u8; 3]; 2] {
    // a = (0, 0), b = (1, 0), c = (0, 1), d = (1, 1), geteilt von a nach d
    [[a, d, b], [a, c, d]]
}
/// Nummer in der Kachel eines Punkts auf Kante `side`
pub fn rim(side: usize, k: usize) -> usize {
    match side {
        0 => k,
        1 => k * SIDE + QUADS,
        2 => QUADS * SIDE + QUADS - k,
        _ => (QUADS - k) * SIDE,
    }
}
/// `open`: Felder ohne Boden
pub fn topology(open: &[u32]) -> Topology {
    let mut t = Topology::default();
    for cz in 0..QUADS / PACK {
        for cx in 0..QUADS / PACK {
            let (v0, t0) = (t.verts.len(), t.tris.len());
            for j in 0..=PACK {
                t.verts.extend((0..=PACK).map(|i| ((cz * PACK + j) * SIDE + cx * PACK + i) as u32));
            }
            for j in 0..PACK {
                for i in 0..PACK {
                    let field = ((cz * PACK + j) * QUADS + cx * PACK + i) as u32;
                    if open.binary_search(&field).is_err() {
                        let a = (j * (PACK + 1) + i) as u8;
                        t.tris.extend(quad(a, a + 1, a + 8, a + 9));
                    }
                }
            }
            t.clusters.push([v0 as u32, 64, t0 as u32, (t.tris.len() - t0) as u32]);
        }
    }
    t.ground = t.clusters.len();
    for part in 0..8 {
        let (side, from) = (part / 2, part % 2 * 28);
        let (v0, t0) = (t.verts.len(), t.tris.len());
        for k in from..=from + 28 {
            t.verts.push(rim(side, k) as u32);
            t.verts.push((SIDE * SIDE + side * SIDE + k) as u32);
        }
        for k in 0..28u8 {
            let a = k * 2;
            // Von außen gesehen vorn
            t.tris.extend([[a, a + 2, a + 1], [a + 2, a + 3, a + 1]]);
        }
        t.clusters.push([v0 as u32, 58, t0 as u32, 56]);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    fn point(v: u32) -> Vec3 {
        let v = v as usize;
        if v < SIDE * SIDE {
            return Vec3::new((v % SIDE) as f32, 0.0, (v / SIDE) as f32);
        }
        let k = v - SIDE * SIDE;
        point(rim(k / SIDE, k % SIDE) as u32) - Vec3::Y
    }
    #[test]
    fn everything_faces_up_or_out() {
        let t = topology(&[]);
        assert_eq!((t.clusters.len(), t.ground), (72, 64));
        let mut count = 0;
        for (k, c) in t.clusters.iter().enumerate() {
            assert!(c[1] <= 64 && c[3] <= 124);
            for f in &t.tris[c[2] as usize..][..c[3] as usize] {
                let [a, b, d] = f.map(|i| point(t.verts[c[0] as usize + i as usize]));
                let n = (b - a).cross(d - a);
                if k < 64 {
                    assert!(n.y > 0.0);
                } else {
                    let mid = Vec3::new(QUADS as f32 * 0.5, 0.0, QUADS as f32 * 0.5);
                    assert!(n.dot(a - mid) > 0.0, "{k}");
                }
                count += 1;
            }
        }
        assert_eq!(count, QUADS * QUADS * 2 + 448);
        assert_eq!(topology(&[0, 1, 57]).tris.len(), count - 6);
    }
}
