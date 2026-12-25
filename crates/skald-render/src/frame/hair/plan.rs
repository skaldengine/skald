use crate::{GroomDesc, Level};

pub fn most(q: Level) -> u32 {
    q.of([0, 16_000, 45_000, 100_000, 220_000])
}
pub const MOST: u32 = 500_000;
pub const GUIDES: u32 = 1024;
pub const SEGS: u32 = 8;
const THIN: f32 = 0.35;
const WIDE: f32 = 1.2;
const SHOWS: [f32; 2] = [2.0, 6.0];

pub fn grown(g: &GroomDesc, area: f32) -> (u32, f32) {
    let wanted = (g.density * area * 1e4).max(1.0);
    let n = wanted.min(MOST as f32);
    (n.ceil() as u32, wanted / n)
}
pub fn guides(hairs: u32, area: f32) -> u32 {
    ((area / 9e-4) as u32).clamp(32, GUIDES).min(hairs)
}
pub fn per_metre(focal: f32, dist: f32, radius: f32) -> f32 {
    focal / (dist - radius * 0.5).max(0.25)
}
pub fn shows(length: f32, px: f32) -> bool {
    length * px > SHOWS[0]
}

pub fn in_view(res: [f32; 2], size: f32, open: f32) -> f32 {
    let part: f32 = res.iter().map(|r| (r / size.max(1.0)).min(1.0)).product();
    ((part * 1.5).min(1.0) * (0.6 + 0.4 * open.clamp(0.0, 1.0))).max(0.1)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub count: u32,
    pub segs: u32,
    pub wider: f32,
    pub seen: f32,
}
impl Share {
    pub fn room(&self) -> u32 {
        ((self.count as f32 * self.seen) as u32).saturating_add(64).min(self.count)
    }
}
pub fn wants(n: u32, width: f32, length: f32, px: f32, there: f32, curly: bool) -> Share {
    let (wide, long) = (width * px, length * px);
    let t = ((long - SHOWS[0]) / (SHOWS[1] - SHOWS[0])).clamp(0.0, 1.0);
    let come = t * t * (3.0 - 2.0 * t) * there.clamp(0.0, 1.0);
    let thin = (wide / THIN).min(1.0);
    let segs = match long {
        l if l > 48.0 || curly && l > 16.0 => SEGS,
        l if l > 14.0 => SEGS / 2,
        _ => SEGS / 4,
    };
    Share { count: (n as f32 * thin * come) as u32, segs, wider: broad(wide, thin), seen: 1.0 }
}
fn broad(wide: f32, share: f32) -> f32 {
    (1.0 / share.max(1e-4)).min(WIDE / wide.max(1e-6)).max(1.0)
}
pub fn fit(all: &mut [(Share, f32)], most: u32) {
    let sum: f64 = all.iter().map(|s| s.0.count as f64 * s.0.seen as f64).sum();
    if sum <= most as f64 {
        return;
    }
    let k = (most as f64 / sum) as f32;
    for (s, wide) in all {
        s.count = (s.count as f32 * k) as u32;
        s.wider = broad(*wide, k / s.wider);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wolf(dist: f32) -> Share {
        wants(200_000, 0.00015, 0.05, per_metre(870.0, dist, 0.7), 1.0, false)
    }
    #[test]
    fn far_hair_is_fewer_and_wider_and_then_gone() {
        let all = [0.8, 2.0, 5.0, 12.0, 25.0].map(wolf);
        for w in all.windows(2) {
            assert!(w[1].count < w[0].count && w[1].wider >= w[0].wider && w[1].segs <= w[0].segs, "{all:?}");
        }
        assert_eq!(wolf(60.0).count, 0);
        assert!(shows(0.05, per_metre(870.0, 10.0, 0.7)) && !shows(0.05, per_metre(870.0, 60.0, 0.7)));
    }
    #[test]
    fn what_is_missing_is_made_up_for_until_it_would_look_like_noodles() {
        let s = wolf(2.0);
        let px = per_metre(870.0, 2.0, 0.7);
        let (whole, left) = (200_000.0 * 0.00015, s.count as f32 * s.wider * 0.00015);
        assert!((left / whole - 1.0).abs() < 0.02, "{left} of {whole}");
        assert!(wolf(12.0).wider * 0.00015 * per_metre(870.0, 12.0, 0.7) <= WIDE * 1.001);
        assert_eq!(wants(100, 0.01, 0.5, px * 4.0, 1.0, false).wider, 1.0);
    }
    #[test]
    fn the_limit_holds_for_all_together() {
        let px = per_metre(870.0, 1.0, 0.7);
        let one = (wolf(1.0), 0.00015 * px);
        let mut all = vec![one; 6];
        fit(&mut all, 45_000);
        assert!(all.iter().map(|s| s.0.count).sum::<u32>() <= 45_000);
        assert!(all[0].0.wider > one.0.wider);
        let mut few = vec![one];
        fit(&mut few, u32::MAX);
        assert_eq!(few[0], one);
        assert_eq!(most(Level::Off), 0);
    }
    #[test]
    fn a_coat_close_up_gets_the_hairs_nobody_sees() {
        let far = in_view([1920.0, 1080.0], 500.0, 0.0);
        let close = in_view([1920.0, 1080.0], 4000.0, 0.0);
        assert!(close < far && far < 1.0 && close >= 0.1, "{close} {far}");
        assert_eq!(in_view([1920.0, 1080.0], 500.0, 1.0), 1.0);
        let px = per_metre(870.0, 1.0, 0.7);
        let mut all = vec![(Share { seen: 0.25, ..wolf(1.0) }, 0.00015 * px)];
        all[0].0.count = 200_000;
        fit(&mut all, 45_000);
        let s = all[0].0;
        assert!(s.count > 170_000 && s.room() <= 45_100, "{s:?} {}", s.room());
    }
    #[test]
    fn a_large_coat_grows_no_more_than_the_card_can_keep() {
        let g = GroomDesc { density: 100.0, ..Default::default() };
        assert_eq!(grown(&g, 0.01), (10_000, 1.0));
        let (n, more) = grown(&g, 1.2);
        assert!(n == MOST && (more - 2.4).abs() < 1e-3);
        assert_eq!((guides(10_000, 1.2), guides(20, 0.001)), (GUIDES, 20));
    }
}
