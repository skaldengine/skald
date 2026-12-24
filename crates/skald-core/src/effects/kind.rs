//! Aus der Beschreibung einer Quelle wird, was die Karte liest: Verläufe an festen Stellen, Kräfte, ein Muster-Stoß.
use super::desc::{EmitterDesc, Hit, InFlow, InWater, LookName, When};
use skald_render::{self as r, EffectBatch, EffectKind, STEPS, Shade};

/// Zwischen den Stützstellen einer Kurve, davor und dahinter gilt die nächste
fn along<const N: usize>(keys: &[[f32; N]], q: f32) -> [f32; N] {
    let Some(b) = keys.iter().position(|k| k[0] >= q) else { return keys[keys.len() - 1] };
    if b == 0 {
        return keys[0];
    }
    let (a, b) = (&keys[b - 1], &keys[b]);
    let t = (q - a[0]) / (b[0] - a[0]).max(1e-6);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
pub(super) fn half(v: f32) -> u32 {
    let f = v.clamp(-60000.0, 60000.0);
    // Auf halbe Genauigkeit runden, ohne Sonderfälle: Kleineres als 2^-14 wird null
    let b = f.to_bits();
    let (sign, exp, man) = (b >> 31 << 15, (b >> 23 & 255) as i32 - 112, b >> 13 & 1023);
    if exp <= 0 { sign } else { sign | (exp as u32) << 10 | man }
}
fn two(a: f32, b: f32) -> u32 {
    half(a) | half(b) << 16
}

impl EmitterDesc {
    /// Leuchtet es selbst, oder braucht es Licht?
    pub fn is_lit(&self) -> f32 {
        use LookName::*;
        let own = !matches!(self.look, Smoke | Chunk | Drop | Leaf | Mote | Shard | Paper | Bubble | Coin | Stain);
        self.lit.unwrap_or(if own { 0.0 } else { 1.0 })
    }
    /// Was sie tut, solange der Rauch ihres Effekts gerechnet wird
    pub fn beside_flow(&self) -> InFlow {
        let puffs = self.model.is_empty() && matches!(self.look, LookName::Smoke | LookName::Flame);
        self.in_flow.unwrap_or(if puffs { InFlow::Hide } else { InFlow::Keep })
    }
    /// Mit anderen Werten für seinen Shader
    pub fn shaded(&self, more: &Shade) -> Self {
        let mut e = self.clone();
        e.values.extend(more.clone());
        e
    }
    /// Richten sich seine Teilchen nach ihrer Quelle, solange sie leben?
    pub fn is_tied(&self) -> bool {
        self.follow != 0.0 || self.pull != 0.0 || self.orbit != 0.0
    }
    fn fading(&self, q: f32) -> f32 {
        let up = if self.fade[0] > 0.0 { (q / self.fade[0]).min(1.0) } else { 1.0 };
        let down = if self.fade[1] > 0.0 { ((1.0 - q) / self.fade[1]).min(1.0) } else { 1.0 };
        up * down.powf(1.4)
    }
    /// `child`: Platz der Vorlage und Anzahl
    pub fn kind(&self, child: Option<(u32, u32)>) -> EffectKind {
        let at = |i: usize| i as f32 / (STEPS - 1) as f32;
        let color = std::array::from_fn(|i| {
            let q = at(i);
            let c = if self.colors.is_empty() { [q, 1.0, 1.0, 1.0, 1.0] } else { along(&self.colors, q) };
            let c: [f32; 4] = std::array::from_fn(|k| c[k + 1] * self.color[k]);
            [two(c[0], c[1]), two(c[2], c[3] * self.fading(q))]
        });
        let grow = |i: usize| if self.grow.is_empty() { 1.0 } else { along(&self.grow, at(i))[1] };
        let hit = match self.hit {
            Hit::None => 0,
            Hit::Slide => r::HIT_SLIDE,
            Hit::Bounce => r::HIT_BOUNCE,
            Hit::Land => r::HIT_LAND,
            Hit::Die => r::HIT_DIE,
        };
        let water = match self.water {
            InWater::Ignore => 0,
            InWater::Die => r::FX_WATER | r::FX_SINKS,
            InWater::Float => r::FX_WATER | r::FX_FLOATS,
        };
        let born = match (child, self.child_on) {
            (None, _) => 0,
            (_, When::Hit) => r::FX_CHILD_HIT,
            (_, When::End) => r::FX_CHILD_END,
        };
        let long = match self.look {
            LookName::Spark | LookName::Glow => 0.022,
            LookName::Drop => 0.012,
            _ => 0.0,
        };
        EffectKind {
            color,
            size: std::array::from_fn(|i| two(grow(i * 2), grow(i * 2 + 1))),
            look: match self.look {
                LookName::Smoke => r::LOOK_SMOKE,
                LookName::Glow => r::LOOK_GLOW,
                LookName::Chunk => r::LOOK_CHUNK,
                LookName::Spark => r::LOOK_SPARK,
                LookName::Flame => r::LOOK_FLAME,
                LookName::Drop => r::LOOK_DROP,
                LookName::Leaf => r::LOOK_LEAF,
                LookName::Mote => r::LOOK_MOTE,
                LookName::Flash => r::LOOK_FLASH,
                LookName::Star => r::LOOK_STAR,
                LookName::Shard => r::LOOK_SHARD,
                LookName::Paper => r::LOOK_PAPER,
                LookName::Bubble => r::LOOK_BUBBLE,
                LookName::Ring => r::LOOK_RING,
                LookName::Shell => r::LOOK_SHELL,
                LookName::Coin => r::LOOK_COIN,
                LookName::Arc => r::LOOK_ARC,
                LookName::Rune => r::LOOK_RUNE,
                LookName::Crack => r::LOOK_CRACK,
                LookName::Stain => r::LOOK_STAIN,
                LookName::Vortex => r::LOOK_VORTEX,
                LookName::Zap => r::LOOK_ZAP,
                LookName::Haze => r::LOOK_HAZE,
                LookName::Shock => r::LOOK_SHOCK,
            },
            flags: hit | water | born | if self.sink { r::FX_SINK } else { 0 },
            gravity: self.gravity,
            drag: self.drag,
            wind: self.wind,
            swirl: self.swirl,
            swirl_scale: 1.0 / self.swirl_size.max(0.02),
            swirl_speed: 0.45,
            bounce: self.bounce,
            ground: self.ground,
            lit: self.is_lit(),
            stretch: self.stretch.unwrap_or(long),
            spin: self.spin.to_radians(),
            soft: self.soft,
            child: child.map_or(0, |c| c.0),
            childs: child.map_or(0, |c| c.1),
            palette: std::array::from_fn(|i| self.palette.get(i).map_or([0; 2], |c| [two(c[0], c[1]), two(c[2], 1.0)])),
            palette_n: self.palette.len() as u32,
            follow: self.follow,
            pull: self.pull,
            orbit: self.orbit,
            pull_at: self.pull_at.into(),
            pull_range: self.pull_range,
            trail: self.trail,
            trail_width: self.trail_width,
            // Trägt `fx/looks.rs` ein
            own: 0,
            sweep: self.sweep.to_radians(),
        }
    }
    /// Stoß am Nullpunkt mit dem, was in der Datei steht. Die Farbe steckt schon in der Art
    pub fn batch(&self, kind: u32) -> EffectBatch {
        EffectBatch {
            pos: [0.0; 3],
            count: self.burst,
            step: [0.0; 3],
            kind,
            area: self.area.into(),
            shape: self.shape as u32,
            vel: self.vel.into(),
            spread: self.spread,
            rot: [0.0, 0.0, 0.0, 1.0],
            tint: [1.0; 4],
            life: self.life,
            size: self.size,
            age: 0.0,
            span: 0.0,
            outward: self.outward,
            seed: 0,
            first: 0,
            home: 0,
            thing: 0,
            tris: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_numbers() {
        assert_eq!([half(1.0), half(0.5), half(-2.0), half(0.0)], [0x3c00, 0x3800, 0xc000, 0]);
        assert_eq!(half(1e9), half(60000.0));
    }
    #[test]
    fn curves_hold_their_ends() {
        let k = [[0.2, 1.0], [0.6, 3.0]];
        assert_eq!(along(&k, 0.0)[1], 1.0);
        assert!((along(&k, 0.4)[1] - 2.0).abs() < 1e-5);
        assert_eq!(along(&k, 1.0)[1], 3.0);
    }
}
