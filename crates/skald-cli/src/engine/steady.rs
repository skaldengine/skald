use super::{
    Engine, Eye,
    measure::{Times, after, measure},
};
use anyhow::Result;
use std::time::{Duration, Instant};

const BLOCK: u32 = 24;
const BLOCKS: u32 = 5;
const LAST: usize = 4;
const LEAST: Duration = Duration::from_secs(2);
const MOST: Duration = Duration::from_secs(15);

pub struct Warm {
    pub frames: u32,
    pub first: f32,
    pub last: [f32; 2],
    pub calm: bool,
    pub making: bool,
}
pub fn warm_up(e: &mut Engine, eye: &Eye) -> Result<Warm> {
    let begin = Instant::now();
    let mut all = vec![];
    loop {
        all.push(measure(e, eye, BLOCK)?.total);
        let (time, making) = (begin.elapsed(), !e.r.making().begun.is_empty());
        let calm = !making && time >= LEAST && is_calm(&all);
        if calm || time >= MOST {
            let last = range(&all[all.len().saturating_sub(LAST)..]);
            return Ok(Warm { frames: all.len() as u32 * (BLOCK + 4), first: all[0], last, calm, making });
        }
    }
}
pub fn steady(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Times> {
    let each = frames.div_ceil(BLOCKS).next_multiple_of(8);
    let blocks = (0..BLOCKS).map(|k| after(e, eye, if k == 0 { 4 } else { 0 }, each));
    Ok(typical(&blocks.collect::<Result<Vec<_>>>()?))
}
pub fn typical(all: &[Times]) -> Times {
    let mut names: Vec<&String> = vec![];
    for (n, _) in all.iter().flat_map(|t| &t.passes) {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let of = |t: &Times, n: &String| t.passes.iter().filter(|p| p.0 == *n).map(|p| p.1).sum::<f32>();
    let passes = names.into_iter().map(|n| (n.clone(), middle(all.iter().map(|t| of(t, n)).collect())));
    Times { passes: passes.collect(), total: middle(all.iter().map(|t| t.total).collect()), parts: vec![] }
}
pub fn middle(mut all: Vec<f32>) -> f32 {
    all.sort_by(f32::total_cmp);
    let n = all.len();
    if n == 0 { 0.0 } else { (all[(n - 1) / 2] + all[n / 2]) * 0.5 }
}
pub fn range(all: &[f32]) -> [f32; 2] {
    let least = all.iter().copied().reduce(f32::min).unwrap_or(0.0);
    [least, all.iter().copied().reduce(f32::max).unwrap_or(0.0)]
}
pub fn alike(all: &[f32]) -> bool {
    let [least, most] = range(all);
    most - least <= slack(least)
}
pub fn slack(ms: f32) -> f32 {
    (ms * 0.03).max(0.05)
}
fn is_calm(all: &[f32]) -> bool {
    all.len() >= LAST && alike(&all[all.len() - LAST..])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn times(total: f32, passes: &[(&str, f32)]) -> Times {
        Times { passes: passes.iter().map(|p| (p.0.to_string(), p.1)).collect(), total, parts: vec![] }
    }
    #[test]
    fn a_card_that_still_gets_faster_is_not_calm() {
        let clock = |k: usize| 14.0 + 6.0 * 0.6f32.powi(k as i32);
        let all: Vec<f32> = (0..20).map(clock).collect();
        let calm = (1..=20).find(|n| is_calm(&all[..*n])).unwrap();
        assert!((8..14).contains(&calm), "{calm}");
        assert!((all[calm - 1] - 14.0).abs() < 0.15, "{}", all[calm - 1]);
        assert!(!is_calm(&[14.0; 3]), "too little to say so");
        assert!(is_calm(&[0.0; 4]) && is_calm(&[0.4, 0.42, 0.44, 0.41]), "a short picture is never exact");
        assert!(!is_calm(&[14.0, 14.1, 17.4, 14.0]));
    }
    #[test]
    fn a_disturbance_does_not_reach_the_result() {
        let calm = times(14.0, &[("denoise", 2.0), ("glass", 1.0)]);
        let hit = times(31.0, &[("denoise", 9.0), ("glass", 1.0), ("rare", 4.0)]);
        let other = times(14.2, &[("denoise", 2.2), ("glass", 1.2)]);
        let t = typical(&[hit, calm, other]);
        assert_eq!((t.total, t.passes.len()), (14.2, 3));
        assert_eq!(t.passes[0], ("denoise".into(), 2.2));
        assert_eq!(t.passes[2], ("rare".into(), 0.0));
    }
    #[test]
    fn the_middle_lies_between_two() {
        assert_eq!((middle(vec![]), middle(vec![3.0]), middle(vec![9.0, 1.0, 2.0, 4.0])), (0.0, 3.0, 3.0));
        assert_eq!((range(&[]), range(&[2.0, 1.0, 3.0])), ([0.0; 2], [1.0, 3.0]));
    }
}
