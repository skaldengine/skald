//! Kugeln in `groom`: wo auf einem Material Haare wachsen, ohne dass jemand Farben an die Ecken malt.
use super::{Channel, GroomDesc};
use crate::gpu_types::GlassGpu;
use anyhow::{Result, ensure};
use bytemuck::Zeroable;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Mehr Kugeln je Material kennt der Shader nicht
const SPOTS: usize = 4;
/// Kugel im Modell, in der Haare wachsen. So geht ein Schopf ohne Farben an den Ecken
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SpotDesc {
    /// Mitte, Radius, und auf wie vielen Metern sie zum Rand hin kürzer werden
    pub at: [f32; 3],
    pub size: f32,
    pub soft: f32,
    /// Hier wachsen keine, auch wenn eine frühere Kugel es wollte
    pub cut: bool,
}
impl Default for SpotDesc {
    fn default() -> Self {
        Self { at: [0.0; 3], size: 0.1, soft: 0.02, cut: false }
    }
}
impl GroomDesc {
    pub(super) fn check_spots(&self, name: &str) -> Result<()> {
        ensure!(
            self.spots.len() <= SPOTS,
            "Material '{name}': groom.spots has {} entries, at most {SPOTS} are possible. Paint a mask instead",
            self.spots.len()
        );
        for s in &self.spots {
            ensure!(
                s.size > 0.0 && s.soft >= 0.0 && s.at.iter().all(|c| c.is_finite()),
                "Material '{name}': a spot in groom.spots needs a size above 0 and a soft of at least 0, both in metres"
            );
        }
        ensure!(
            !self.spots.first().is_some_and(|s| s.cut),
            "Material '{name}': the first of groom.spots says where hair grows, only later ones can cut"
        );
        Ok(())
    }
    /// Wächst auf einem Dreieck etwas? `color`: größte Farbe seiner Ecken, `size`: etwa seine Kantenlänge.
    /// Gegenstück: `spots_at` in shaders/groom_spots.slang
    pub(in crate::res) fn grows(&self, mid: Vec3, color: [u8; 4], size: f32) -> bool {
        let mask = match self.mask {
            Channel::None => 255,
            c => color[c as usize - 1],
        };
        let mut on = self.spots.is_empty();
        for s in &self.spots {
            // Was nur berührt wird, bleibt: Genau entscheidet jedes Haar für sich
            let far = mid.distance(s.at.into());
            on = if s.cut { on && far > s.size - s.soft - size } else { on || far < s.size + size };
        }
        mask > 10 && on
    }
    /// Kugeln für die Shader: Mitte und Radius, dazu der weiche Rand, negativ heißt Schnitt
    pub(super) fn balls(&self) -> ([[f32; 4]; SPOTS], [f32; SPOTS]) {
        let (mut balls, mut soft) = ([[0.0; 4]; SPOTS], [0.0; SPOTS]);
        for (k, s) in self.spots.iter().enumerate().take(SPOTS) {
            balls[k] = [s.at[0], s.at[1], s.at[2], s.size];
            soft[k] = s.soft.max(1e-4) * if s.cut { -1.0 } else { 1.0 };
        }
        (balls, soft)
    }
}
/// Und wo sie wachsen. Was Haare hat, ist kein Glas: Die Kugeln stehen in dessen Zeile, siehe `groom_of`
pub(in crate::res) fn spots(g: &GroomDesc) -> GlassGpu {
    let ([a, b, c, d], s) = g.balls();
    GlassGpu {
        haze_color: [a[0], a[1], a[2]],
        haze: a[3],
        ior: b[0],
        rough: b[1],
        dispersion: b[2],
        thick: b[3],
        dirt: c[0],
        scratches: c[1],
        flaws: c[2],
        flaw_size: c[3],
        wavy: d[0],
        scale: d[1],
        opacity: d[2],
        rim: d[3],
        rim_power: s[0],
        soft: s[1],
        edge: s[2],
        distort: s[3],
        ..GlassGpu::zeroed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spots_let_hair_grow_and_cut_it_away() {
        let one = |x: f32, cut| SpotDesc { at: [x, 0.0, 0.0], size: 0.1, soft: 0.02, cut };
        let g = GroomDesc { spots: vec![one(0.0, false), one(0.1, true)], ..Default::default() };
        assert!(g.check("scalp").is_ok());
        let at = |x: f32| g.grows(Vec3::new(x, 0.0, 0.0), [255; 4], 0.001);
        assert_eq!([-0.2, -0.05, 0.1, 0.3].map(at), [false, true, false, false]);
        assert_eq!(g.gpu(1.0).soft, [0.02, -0.02, 0.0, 0.0]);
        assert_eq!((spots(&g).haze, spots(&g).soft, spots(&g).kind), (0.1, -0.02, 0));
        let wrong = |s| GroomDesc { spots: s, ..Default::default() }.check("scalp").unwrap_err().to_string();
        assert!(wrong(vec![one(0.0, true)]).contains("cut"));
        assert!(wrong(vec![one(0.0, false); 5]).contains("at most 4"));
    }
}
