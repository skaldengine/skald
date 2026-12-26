use super::Session;
use crate::engine::{Eye, measure};
use anyhow::Result;
use skald_render::{PRESETS, Quality};

const COST: [f32; 4] = [0.36, 0.66, 1.0, 1.75];
const FILL: f32 = 0.85;
const SMALL: [(f32, &str); 2] = [(3500.0, "low"), (6000.0, "medium")];

fn choose(ms: f32, budget: f32, vram: f32) -> &'static str {
    let fits = COST.iter().rposition(|c| ms * c <= budget * FILL).unwrap_or(0);
    let most = SMALL.iter().find(|s| vram < s.0).and_then(|s| PRESETS.iter().position(|p| *p == s.1));
    PRESETS[fits.min(most.unwrap_or(COST.len() - 1))]
}
impl Session {
    pub fn detect(&mut self) -> Result<()> {
        let (size, budget) = (self.e.size, 1000.0 / self.goal());
        let low = if self.e.gpu.limits.is_small() { Some(self.takes("low")?) } else { None };
        let (ms, p) = match low.filter(|ms| *ms > budget) {
            Some(ms) => (ms, PRESETS[0]),
            None => {
                let (ms, vram) = (self.takes("high")?, self.e.gpu.memory().1 as f32 / 1e6);
                (ms, choose(ms, budget, vram))
            }
        };
        log::info!("Measured {ms:.1} ms at {}×{} on {}: quality {p}", size[0], size[1], self.e.gpu.limits.name);
        self.e.game.eval(&format!("settings:set('graphics.preset', '{p}')"))?;
        self.e.obey(false);
        self.calm = 0;
        Ok(())
    }
    fn takes(&mut self, preset: &str) -> Result<f32> {
        let q = std::mem::replace(&mut self.e.r.quality, Quality::preset(preset).unwrap_or_default());
        let t = measure::measure(&mut self.e, &Eye::default(), 6);
        self.e.r.quality = q;
        Ok(t?.total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strong_cards_get_more() {
        let at = |ms, vram| choose(ms, 16.6, vram);
        assert_eq!((at(5.0, 16e3), at(12.0, 8e3), at(20.0, 8e3), at(90.0, 8e3)), ("ultra", "high", "medium", "low"));
        assert_eq!((at(5.0, 3e3), at(5.0, 5e3)), ("low", "medium"));
        assert!(COST.is_sorted());
    }
}
