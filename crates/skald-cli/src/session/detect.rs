use super::Session;
use crate::engine::{Eye, measure};
use anyhow::Result;
use skald_render::{PRESETS, Quality};

const COST: [f32; 4] = [0.36, 0.66, 1.0, 1.75];
const FILL: f32 = 0.85;
const BY_ITSELF: usize = 2;
const SMALL: [(f32, &str); 2] = [(3500.0, "low"), (6000.0, "medium")];

fn most(vram: f32) -> usize {
    let small = SMALL.iter().find(|s| vram < s.0).and_then(|s| PRESETS.iter().position(|p| *p == s.1));
    small.unwrap_or(COST.len() - 1)
}
fn choose(ms: f32, budget: f32, vram: f32, limit: usize) -> &'static str {
    let fits = COST.iter().rposition(|c| ms * c <= budget * FILL).unwrap_or(0);
    PRESETS[fits.min(most(vram)).min(limit)]
}
fn careful(small: bool, vram: f32) -> &'static str {
    if small { PRESETS[0] } else { PRESETS[most(vram).min(BY_ITSELF)] }
}
impl Session {
    pub fn choose_by_itself(&mut self) {
        let s = self.e.settings();
        self.unmeasured = s.is_open() && !s.catalog.settled;
        if self.unmeasured {
            self.guess();
        }
    }
    fn guess(&mut self) {
        let p = careful(self.e.gpu.limits.is_small(), self.vram());
        self.e.game.world.borrow_mut().desk.settings.guess(p);
        self.e.obey(false);
        log::info!("Quality {p} until a scene in 3D was measured");
    }
    fn vram(&self) -> f32 {
        self.e.gpu.memory().1 as f32 / 1e6
    }
    pub fn follow_quality(&mut self, hidden: bool) -> Result<()> {
        if hidden || self.e.is_waiting() {
            return Ok(());
        }
        let (asked, flat, open) = {
            let mut w = self.e.game.world.borrow_mut();
            (std::mem::take(&mut w.desk.detect), w.is_flat(), w.desk.settings.is_open())
        };
        self.unmeasured &= open;
        match (asked, flat) {
            (true, true) => {
                self.unmeasured = true;
                self.guess();
            }
            (true, false) => self.detect(COST.len() - 1)?,
            (false, false) if self.unmeasured => {
                let own = self.e.game.world.borrow().desk.settings.saved.clone();
                self.detect(BY_ITSELF)?;
                let s = &mut self.e.game.world.borrow_mut().desk.settings;
                own.values.into_iter().for_each(|(k, v)| drop(s.set(&k, v)));
                own.named.into_iter().for_each(|(k, v)| drop(s.insist(&k, v)));
            }
            _ => return Ok(()),
        }
        self.e.obey(false);
        Ok(())
    }
    fn detect(&mut self, limit: usize) -> Result<()> {
        self.unmeasured = false;
        let (size, budget) = (self.e.size, 1000.0 / self.goal());
        let low = if self.e.gpu.limits.is_small() { Some(self.takes("low")?) } else { None };
        let (ms, p) = match low.filter(|ms| *ms > budget) {
            Some(ms) => (ms, PRESETS[0]),
            None => {
                let ms = self.takes("high")?;
                (ms, choose(ms, budget, self.vram(), limit))
            }
        };
        log::info!("Measured {ms:.1} ms at {}×{} on {}: quality {p}", size[0], size[1], self.e.gpu.limits.name);
        self.e.game.eval(&format!("settings:set('graphics.preset', '{p}')"))?;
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
    fn a_card_nobody_measured_gets_a_careful_quality() {
        let cards = [(true, 16e3), (false, 3e3), (false, 5e3), (false, 24e3)];
        assert_eq!(cards.map(|(small, vram)| careful(small, vram)), ["low", "low", "medium", "high"]);
    }
    #[test]
    fn strong_cards_get_more() {
        let at = |ms, vram| choose(ms, 16.6, vram, 3);
        assert_eq!((at(5.0, 16e3), at(12.0, 8e3), at(20.0, 8e3), at(90.0, 8e3)), ("ultra", "high", "medium", "low"));
        assert_eq!((at(5.0, 3e3), at(5.0, 5e3)), ("low", "medium"));
        assert!(COST.is_sorted());
        assert_eq!((choose(0.2, 16.6, 16e3, BY_ITSELF), choose(20.0, 16.6, 16e3, BY_ITSELF)), ("high", "medium"));
    }
}
