//! Die Zeilen der behaarten Flächen: wie viele Haare jede bekommt, und dieselben noch einmal für die Sonne.
use super::{
    gpu::HairGpu,
    plan::{self, Share},
    shade::TILES,
};

/// Rechenschritte der Bewegung: Bei wenigen Bildern in der Sekunde mehr davon
pub fn steps(dt: f32) -> u32 {
    if dt > 0.0 { ((dt * 90.0).ceil() as u32).clamp(1, 3) } else { 0 }
}
/// Wie viele Haare eine Fläche in diesem Bild bekommt
pub fn give(r: &mut HairGpu, s: &Share) {
    // Solange ein Fell noch wächst, sind die da sind breiter
    let there = r.count.min(s.count);
    r.wider = s.wider * (s.count as f32 / there.max(1) as f32).clamp(1.0, 4.0);
    (r.count, r.segs) = (there, s.segs);
    r.room = Share { count: there, ..*s }.room();
}
/// Die nächsten Flächen noch einmal von der Sonne aus: weniger Haare, die zusammen genauso viel Licht schlucken
pub fn shadows(rows: &mut Vec<HairGpu>, shares: &[(Share, f32)], most: u32) {
    let near = rows.iter().zip(shares).filter(|(r, s)| r.count > 0 && s.0.count > 0).map(|(r, _)| *r);
    let mut suns: Vec<_> = near.take(if most > 0 { TILES } else { 0 }).collect();
    for (k, r) in suns.iter_mut().enumerate() {
        // Haare, die im Bild gerade ausgeblendet werden, werfen auch keinen Schatten mehr
        r.count = r.count.min(most);
        r.room = r.count;
        r.wider = (r.grown as f32 / r.count as f32).min(r.grown as f32 / most as f32 * 2.0).max(1.0);
        (r.segs, r.sun) = (plan::SEGS / 2, k as u32);
    }
    rows.append(&mut suns);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::hair::gpu::NONE;
    use bytemuck::Zeroable;
    fn row(grown: u32, count: u32) -> HairGpu {
        HairGpu { grown, count, segs: plan::SEGS, sun: NONE, ..HairGpu::zeroed() }
    }
    #[test]
    fn the_sun_sees_fewer_hairs_that_swallow_as_much() {
        let share = |count| (Share { count, segs: 4, wider: 1.0, seen: 1.0 }, 1.0);
        let mut rows = vec![row(100_000, 50_000), row(50_000, 0), row(20_000, 20_000)];
        shadows(&mut rows, &[share(50_000), share(0), share(20_000)], 10_000);
        assert_eq!(rows.len(), 5);
        assert_eq!((rows[3].count, rows[3].sun, rows[3].wider), (10_000, 0, 10.0));
        assert_eq!((rows[4].count, rows[4].sun, rows[4].wider), (10_000, 1, 2.0));
        let mut none = vec![row(10, 10)];
        shadows(&mut none, &[share(10)], 0);
        assert_eq!(none.len(), 1);
    }
    #[test]
    fn a_coat_that_still_grows_shows_wider_hairs() {
        let mut r = row(100_000, 15_000);
        give(&mut r, &Share { count: 30_000, segs: 4, wider: 1.5, seen: 1.0 });
        assert_eq!((r.count, r.wider, r.segs), (15_000, 3.0, 4));
        let mut r = row(100_000, 100_000);
        give(&mut r, &Share { count: 30_000, segs: 4, wider: 1.5, seen: 1.0 });
        assert_eq!((r.count, r.wider, r.room), (30_000, 1.5, 30_000));
    }
    #[test]
    fn motion_takes_more_steps_when_frames_are_slow() {
        assert_eq!([0.0, 0.008, 1.0 / 60.0, 1.0 / 30.0, 0.5].map(steps), [0, 1, 2, 3, 3]);
    }
}
