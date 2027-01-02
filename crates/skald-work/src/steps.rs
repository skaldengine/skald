use crate::Instant;
use std::fmt::{Display, Formatter, Result};

const LONG: f32 = 1.0;
const SEEN: f32 = 0.005;

pub struct Steps {
    begun: Instant,
    parts: Vec<(&'static str, f32)>,
}
impl Steps {
    pub fn new() -> Self {
        Self { begun: Instant::now(), parts: vec![] }
    }
    pub fn done(&mut self, name: &'static str) {
        let before = self.all();
        self.parts.push((name, self.begun.elapsed().as_secs_f32() - before));
    }
    pub fn join(&mut self, of: Self) {
        self.parts.extend(of.parts);
    }
    pub fn listed(&self) -> String {
        let seen = self.parts.iter().filter(|p| p.1 >= SEEN);
        seen.map(|(name, t)| format!("{name} {t:.2}")).collect::<Vec<_>>().join(", ")
    }
    fn all(&self) -> f32 {
        self.parts.iter().map(|p| p.1).sum()
    }
    pub fn is_long(&self) -> bool {
        self.all() >= LONG
    }
}
impl Default for Steps {
    fn default() -> Self {
        Self::new()
    }
}
impl Display for Steps {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{:.2} s", self.all())?;
        if !self.is_long() {
            return Ok(());
        }
        let parts: Vec<_> = self.parts.iter().map(|(name, t)| format!("{name} {t:.1}")).collect();
        write!(f, " ({})", parts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_slow_work_says_what_took_so_long() {
        let steps = |parts: &[(&'static str, f32)]| Steps { begun: Instant::now(), parts: parts.into() }.to_string();
        assert_eq!(steps(&[("shape", 0.25), ("models", 0.5)]), "0.75 s");
        assert_eq!(steps(&[("shape", 2.0), ("models", 1.5)]), "3.50 s (shape 2.0, models 1.5)");
    }
    #[test]
    fn what_was_measured_inside_counts_once() {
        let of = |parts: &[(&'static str, f32)]| Steps { begun: Instant::now(), parts: parts.into() };
        let mut steps = of(&[("before", -0.5)]);
        steps.join(of(&[("world", 0.25), ("nothing", 0.001), ("entering", 0.1)]));
        assert_eq!(steps.listed(), "world 0.25, entering 0.10");
        steps.done("rest");
        assert!((steps.all() - steps.begun.elapsed().as_secs_f32()).abs() < 0.05, "{}", steps.all());
    }
}
