use std::time::Instant;

const LONG: [(&str, f32); 21] = [
    ("shade_glass", 400.0),
    ("lighting_clear", 325.0),
    ("lighting_sparse_clear", 325.0),
    ("lighting_many_clear", 325.0),
    ("lighting", 245.0),
    ("lighting_sparse", 245.0),
    ("lighting_many", 245.0),
    ("shade_mirrors", 170.0),
    ("volume_update", 145.0),
    ("resolve_rich_marked", 130.0),
    ("cache_update", 125.0),
    ("resolve_marked", 115.0),
    ("resolve_rich", 110.0),
    ("resolve_fine", 98.0),
    ("resolve", 97.0),
    ("resolve_land", 43.0),
    ("resolve_land_snow", 43.0),
    ("shade_panes", 68.0),
    ("composite", 35.0),
    ("resolve_land_stuck", 32.0),
    ("resolve_land_snow_stuck", 32.0),
];
const LARGE: f32 = 300.0;
const PER_KB: [f32; 2] = [0.06, 0.15];
const UNKNOWN: f32 = 10.0;
const SURE: f32 = 20.0;
const OVERDUE: f32 = 0.02;

pub(crate) fn expected(name: &str, bytes: Option<u64>) -> f32 {
    let Some(kb) = bytes.map(|b| b as f32 / 1024.0) else { return UNKNOWN };
    let known = LONG.iter().find(|l| l.0 == name).map(|l| l.1);
    known.unwrap_or(kb * PER_KB[(kb > LARGE) as usize])
}

pub(super) struct Shaders {
    begin: Option<Instant>,
    pub hands: usize,
    open: Vec<f32>,
    now: Vec<(f32, Instant)>,
    done: [f32; 2],
    found: f32,
    sure: bool,
    pub first: bool,
}
impl Shaders {
    pub const fn new() -> Self {
        Self { begin: None, hands: 1, open: vec![], now: vec![], done: [0.0; 2], found: 0.0, sure: false, first: false }
    }
    pub fn of(open: Vec<f32>, hands: usize, sure: bool, t: Instant) -> Self {
        Self { begin: Some(t), hands: hands.max(1), open, sure, ..Self::new() }
    }
    pub fn has_begun(&self) -> bool {
        self.begin.is_some()
    }
    pub fn is_busy(&self) -> bool {
        !self.open.is_empty() || !self.now.is_empty()
    }
    fn take(&mut self, e: f32) {
        self.open.iter().position(|o| *o == e).map(|i| self.open.swap_remove(i));
    }
    pub fn found(&mut self, e: f32) {
        self.take(e);
        self.found += e;
    }
    pub fn start(&mut self, e: f32, t: Instant) {
        self.take(e);
        self.now.push((e, t));
    }
    pub fn end(&mut self, e: f32, begun: Instant, t: Instant) {
        self.now.iter().position(|n| *n == (e, begun)).map(|i| self.now.swap_remove(i));
        self.done[0] += e;
        self.done[1] += (t - begun).as_secs_f32();
    }
    fn pace(&self) -> f32 {
        (SURE + self.done[1]) / (SURE + self.done[0])
    }
    fn rest(&self, t: Instant) -> f32 {
        let pace = self.pace();
        let running = self.now.iter().map(|(e, begun)| {
            let s = (t - *begun).as_secs_f32();
            (e * pace - s).max(s * OVERDUE)
        });
        let all = running.chain(self.open.iter().map(|e| e * pace));
        let (longest, sum) = all.fold((0.0f32, 0.0), |(most, sum), s| (most.max(s), sum + s));
        longest.max(sum / self.hands as f32)
    }
    pub fn left(&self, t: Instant) -> Option<f32> {
        (self.sure && self.done[0] >= SURE).then(|| self.rest(t))
    }
    pub fn share(&self, t: Instant) -> f32 {
        let Some(begin) = self.begin else { return 0.0 };
        if !self.is_busy() {
            return 1.0;
        }
        if self.first {
            let s = (t - begin).as_secs_f32();
            return s / (s + self.rest(t)).max(1e-3);
        }
        let part = |(e, begun): &(f32, Instant)| ((t - *begun).as_secs_f32() / self.pace()).min(e * 0.95);
        let running = self.now.iter().map(|n| n.0).sum::<f32>();
        let done = self.found + self.done[0];
        let all = done + running + self.open.iter().sum::<f32>();
        (done + self.now.iter().map(part).sum::<f32>()) / all.max(1e-3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn play(speed: f32) -> Vec<(f32, Option<f32>, f32)> {
        let all: Vec<f32> = [vec![400.0, 325.0, 245.0, 125.0, 110.0, 97.0, 35.0], vec![2.0; 100]].concat();
        let (zero, mut t, mut next) = (Instant::now(), 0u32, 0);
        let at = |tick: u32| zero + Duration::from_millis(tick as u64 * 100);
        let mut s = Shaders { first: true, ..Shaders::of(all.clone(), 6, true, zero) };
        let (mut now, mut seen) = (vec![], vec![]);
        while next < all.len() || !now.is_empty() {
            while now.len() < 6 && next < all.len() {
                s.start(all[next], at(t));
                now.push((all[next], t));
                next += 1;
            }
            seen.push((t as f32, s.left(at(t)), s.share(at(t))));
            t += 1;
            now.retain(|(e, begun)| {
                let goes_on = ((t - begun) as f32) < e * speed * 10.0;
                if !goes_on {
                    s.end(*e, at(*begun), at(t));
                }
                goes_on
            });
        }
        assert_eq!(s.share(at(t)), 1.0);
        seen.into_iter().map(|(at, left, share)| ((t as f32 - at) / 10.0, left, share)).collect()
    }
    #[test]
    fn what_is_left_is_learned_from_what_is_done() {
        for speed in [1.0, 0.25, 2.0] {
            let all = play(speed);
            let half = all.len() / 2;
            for (real, left, share) in &all[half..] {
                let left = left.expect("enough is known by now");
                assert!((left - real).abs() < 20.0 + real * 0.2, "speed {speed}: {left} instead of {real}");
                assert!((0.3..=1.0).contains(share), "speed {speed}: {share}");
            }
            assert!(all[0].1.is_none() && all[0].2 == 0.0, "nothing is known yet");
        }
    }
    #[test]
    fn a_shader_nobody_measured_counts_by_its_size() {
        let of = |name, kb: u64| expected(name, Some(kb << 10));
        assert_eq!((of("lighting", 700), of("lighting", 1)), (245.0, 245.0));
        assert!(of("mine", 40) < 5.0 && of("mine", 800) > 100.0);
        assert_eq!(expected("lighting", None), UNKNOWN);
        let t = Instant::now();
        let mut s = Shaders::of(vec![UNKNOWN; 9], 2, false, t);
        (0..5).for_each(|_| {
            s.start(UNKNOWN, t);
            s.end(UNKNOWN, t, t);
        });
        assert!(s.left(t).is_none(), "what still has to be translated has no known time");
        assert!((s.share(t) - 5.0 / 9.0).abs() < 1e-3);
    }
}
