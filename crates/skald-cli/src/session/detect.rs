//! Erster Start: ein paar Bilder der geladenen Szene messen und die Stufe wählen, die diese Karte flüssig schafft.
use super::Session;
use crate::engine::{Eye, measure};
use anyhow::Result;
use skald_render::{PRESETS, Quality};

/// Zeit je Stufe im Verhältnis zu `high`, gemessen in einer großen Szene im Freien, siehe docs/en/settings.md
const COST: [f32; 4] = [0.36, 0.66, 1.0, 1.75];
/// Anteil der Bildzeit, den die Karte dauernd brauchen darf
const FILL: f32 = 0.85;
/// Unter so viel Grafikspeicher (MB) hilft auch eine schnelle Karte nicht
const SMALL: [(f32, &str); 2] = [(3500.0, "low"), (6000.0, "medium")];

/// Beste Stufe, die ihre Zeit einhält. `ms`: gemessen mit `high`, `cinematic` ist nie dabei
fn choose(ms: f32, budget: f32, vram: f32) -> &'static str {
    let fits = COST.iter().rposition(|c| ms * c <= budget * FILL).unwrap_or(0);
    let most = SMALL.iter().find(|s| vram < s.0).and_then(|s| PRESETS.iter().position(|p| *p == s.1));
    PRESETS[fits.min(most.unwrap_or(COST.len() - 1))]
}
impl Session {
    /// Dauert etwa eine halbe Sekunde
    pub fn detect(&mut self) -> Result<()> {
        let (q, size) = (self.e.r.quality, self.e.size);
        self.e.r.quality = Quality::default();
        let t = measure::measure(&mut self.e, &Eye::default(), 6);
        self.e.r.quality = q;
        let (ms, vram) = (t?.total, self.e.gpu.memory().1 as f32 / 1e6);
        let budget = 1000.0 / self.goal();
        let p = choose(ms, budget, vram);
        log::info!("Measured {ms:.1} ms at {}×{} on {}: quality {p}", size[0], size[1], self.e.gpu.limits.name);
        self.e.game.eval(&format!("settings:set('graphics.preset', '{p}')"))?;
        self.e.obey(false);
        self.calm = 0;
        Ok(())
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
