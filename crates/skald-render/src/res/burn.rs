//! `burns` eines Materials: wie es Feuer fängt und verbrennt. Gezeichnet wird es wie jedes andere, das Feuer rechnet
//! die Welt in `skald-core/src/world/fires/`.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BurnDesc {
    /// So viele Sekunden leckt eine Flamme daran, bis es Feuer fängt
    pub after: f32,
    /// So lange brennt eine Stelle
    pub seconds: f32,
    /// So schnell läuft das Feuer darüber, in m/s
    pub spread: f32,
    /// Wie hoch die Flammen schlagen und wie sehr sie heizen, 1 = Holz
    pub heat: f32,
    /// Wie schwarz es wird, 0 bis 1
    pub char: f32,
    /// Verbrennt ganz, wie Papier und Heu. Sonst bleibt etwas Schwarzes stehen
    pub away: bool,
    /// Effekt, der auf ihm brennt
    pub effect: String,
}
impl Default for BurnDesc {
    fn default() -> Self {
        Self { after: 4.0, seconds: 60.0, spread: 0.12, heat: 1.0, char: 0.9, away: false, effect: "burning".into() }
    }
}
impl BurnDesc {
    pub fn check(&self, name: &str) -> Result<()> {
        for (key, v) in [("after", self.after), ("seconds", self.seconds), ("spread", self.spread)] {
            ensure!(v > 0.0 && v.is_finite(), "Material '{name}': burns.{key} has to be above 0, it is {v}");
        }
        ensure!(
            self.heat > 0.0 && self.heat <= 10.0,
            "Material '{name}': burns.heat has to be above 0 and at most 10, it is {}",
            self.heat
        );
        ensure!(
            (0.0..=1.0).contains(&self.char),
            "Material '{name}': burns.char goes from 0, as before, to 1, black, it is {}",
            self.char
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_that_make_no_fire_are_refused() {
        assert!(BurnDesc::default().check("wood").is_ok());
        for bad in [
            BurnDesc { after: 0.0, ..Default::default() },
            BurnDesc { seconds: f32::INFINITY, ..Default::default() },
            BurnDesc { heat: 11.0, ..Default::default() },
            BurnDesc { char: 1.2, ..Default::default() },
        ] {
            assert!(bad.check("wood").unwrap_err().to_string().starts_with("Material 'wood': burns."), "{bad:?}");
        }
    }
}
