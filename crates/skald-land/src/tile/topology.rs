//! Alle Kacheln haben dieselben Dreiecke: 8 × 8 Häufchen aus 7 × 7 Feldern, dazu ein Saum nach unten, der Haarrisse zu
//! den Nachbarn verdeckt. Nur wo eine Höhle beginnt, fehlen einige.
use super::{QUADS, SIDE};
use glam::Vec3;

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
/// Feld an Kante `side` zwischen ihren Punkten `k` und `k + 1`
fn along(side: usize, k: usize) -> usize {
    let last = QUADS - 1;
    let (x, z) = [(k, 0), (last, k), (last - k, last), (0, last - k)][side];
    z * QUADS + x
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
        // Wo kein Boden ist, hängt auch kein Saum in die Höhle
        for k in (0..28u8).filter(|k| open.binary_search(&(along(side, from + *k as usize) as u32)).is_err()) {
            let a = k * 2;
            // Von außen gesehen vorn
            t.tris.extend([[a, a + 2, a + 1], [a + 2, a + 3, a + 1]]);
        }
        t.clusters.push([v0 as u32, 58, t0 as u32, (t.tris.len() - t0) as u32]);
    }
    t
}

/// Ein beliebiges Netz in Häufchen: Dreiecke nach ihrem Ort sortiert, dann der Reihe nach, bis eines voll ist
pub fn bunches(points: &[Vec3], tris: &[[u32; 3]]) -> Topology {
    let lo = points.iter().copied().fold(Vec3::MAX, Vec3::min);
    let place = |f: &[u32; 3]| {
        let m = f.iter().map(|i| points[*i as usize]).sum::<Vec3>() / 3.0 - lo;
        // Bits der drei Koordinaten abwechselnd: was nah beieinander liegt, steht auch in der Liste beieinander
        let q = (m * 4.0).as_uvec3();
        (0..16).fold(0u64, |o, b| {
            o | ((q.x >> b & 1) as u64) << (b * 3)
                | ((q.y >> b & 1) as u64) << (b * 3 + 1)
                | ((q.z >> b & 1) as u64) << (b * 3 + 2)
        })
    };
    let mut all: Vec<(u64, &[u32; 3])> = tris.iter().map(|f| (place(f), f)).collect();
    all.sort_by_key(|f| f.0);
    let mut t = Topology::default();
    let mut own: Vec<u32> = vec![];
    let mut first = 0;
    for (_, f) in all {
        let new = f.iter().filter(|i| !own.contains(i)).count();
        if own.len() + new > 64 || t.tris.len() - first >= 124 {
            t.close(&mut own, &mut first);
        }
        t.tris.push(f.map(|i| {
            own.iter().position(|o| *o == i).unwrap_or_else(|| {
                own.push(i);
                own.len() - 1
            }) as u8
        }));
    }
    t.close(&mut own, &mut first);
    t.ground = t.clusters.len();
    t
}
impl Topology {
    fn close(&mut self, own: &mut Vec<u32>, first: &mut usize) {
        if !own.is_empty() {
            let n = (self.tris.len() - *first) as u32;
            self.clusters.push([self.verts.len() as u32, own.len() as u32, *first as u32, n]);
            self.verts.append(own);
            *first = self.tris.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn point(v: u32) -> Vec3 {
        let v = v as usize;
        if v < SIDE * SIDE {
            return Vec3::new((v % SIDE) as f32, 0.0, (v / SIDE) as f32);
        }
        let k = v - SIDE * SIDE;
        point(rim(k / SIDE, k % SIDE) as u32) - Vec3::Y
    }
    #[test]
    fn a_mesh_in_bunches_loses_nothing() {
        let p: Vec<Vec3> =
            (0..900).map(|k| Vec3::new((k % 30) as f32, (k as f32 * 0.3).sin(), (k / 30) as f32)).collect();
        let f: Vec<[u32; 3]> = (0..29 * 29)
            .map(|k| k / 29 * 30 + k % 29)
            .flat_map(|a| [[a, a + 30, a + 1], [a + 1, a + 30, a + 31]])
            .collect();
        let t = bunches(&p, &f);
        let mut back: Vec<[u32; 3]> = t
            .clusters
            .iter()
            .flat_map(|c| {
                t.tris[c[2] as usize..][..c[3] as usize].iter().map(|f| f.map(|i| t.verts[c[0] as usize + i as usize]))
            })
            .collect();
        assert!(t.clusters.iter().all(|c| c[1] <= 64 && c[3] <= 124) && t.clusters.len() < 40, "{}", t.clusters.len());
        let mut f = f;
        (back.sort(), f.sort());
        assert_eq!(back, f);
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
        // Drei Felder und ihre drei Stücke Saum
        assert_eq!(topology(&[0, 1, 57]).tris.len(), count - 12);
    }
}
