use skald_work::Instant;
use std::fmt::{Display, Formatter, Result};

pub(super) struct Steps {
    begun: Instant,
    parts: Vec<(&'static str, f32)>,
}
impl Steps {
    pub fn new() -> Self {
        Self { begun: Instant::now(), parts: vec![] }
    }
    pub fn done(&mut self, name: &'static str) {
        let before: f32 = self.parts.iter().map(|p| p.1).sum();
        self.parts.push((name, self.begun.elapsed().as_secs_f32() - before));
    }
}
impl Display for Steps {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let all: f32 = self.parts.iter().map(|p| p.1).sum();
        write!(f, "{all:.2} s")?;
        if all < 1.0 {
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
    fn only_a_slow_land_says_what_took_so_long() {
        let steps = |parts: &[(&'static str, f32)]| Steps { begun: Instant::now(), parts: parts.into() }.to_string();
        assert_eq!(steps(&[("shape", 0.25), ("models", 0.5)]), "0.75 s");
        assert_eq!(steps(&[("shape", 2.0), ("models", 1.5)]), "3.50 s (shape 2.0, models 1.5)");
    }
}
