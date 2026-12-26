use crate::Frame;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub times: f32,
    pub more_ms: f32,
    pub least_ms: f32,
}
impl Rule {
    pub const PICTURES: Rule = Rule { times: 1.6, more_ms: 6.0, least_ms: 1000.0 / 60.0 };
    pub const STEPS: Rule = Rule { times: 3.0, more_ms: 4.0, least_ms: 5.0 };

    pub fn usual<'f>(&self, now: f32, before: impl Iterator<Item = &'f Frame>) -> Option<f32> {
        if now < self.least_ms {
            return None;
        }
        let mut n = 0;
        let mid = median(before.inspect(|_| n += 1).map(|f| f.ms));
        (n >= ENOUGH && now > mid * self.times && now > mid + self.more_ms).then_some(mid)
    }
}
pub const ENOUGH: usize = 20;
pub const LOOK_BACK: usize = 120;

pub fn median(all: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = all.collect();
    let mid = v.len() / 2;
    if v.is_empty() { 0.0 } else { *v.select_nth_unstable_by(mid, f32::total_cmp).1 }
}
