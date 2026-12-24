//! Das offene Meer in der Welt: Boote ziehen Kielwasser hinter sich her, und starker Wind reißt Gischt von den Kämmen.
use crate::{basin::Wake, fx::FxDesc, scene::Rng, world::World};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Ab diesem Wind stäubt es, m/s
const SPRAY: f32 = 9.0;
/// So viele Stellen je Bild werden nach einem brechenden Kamm gefragt, und so viele stäuben höchstens
const TRIES: usize = 12;
const MOST: usize = 2;
/// So weit um die Kamera
const NEAR: f32 = 42.0;

impl World {
    /// Wind und Grund für den nächsten Schritt des Wassers
    pub(super) fn feel_air(&mut self) {
        let air = self.steady_wind();
        self.pools.feel(air, &self.height);
    }
    /// Einmal je Bild, wenn das Wasser gelaufen ist
    pub(super) fn tend_sea(&mut self) {
        if self.pools.sea.is_none() {
            return;
        }
        let mut boats = vec![];
        for (id, pos, rot, vel, d) in self.phys.sailing() {
            let stern = pos + rot * (d.offset + Vec3::Z * d.size[0] * 0.4);
            if self.wet(stern).is_some_and(|s| (s.y - stern.y).abs() < d.size[2] + 1.0) {
                boats.push(Wake { id, at: stern.xz(), speed: vel.xz().length(), wide: d.size[1] });
            }
        }
        self.pools.trace(&boats);
        self.blow_spray();
    }
    /// Gewürfelt wird aus der Uhr, nicht aus den Zufallszahlen der Welt: Wo die Kamera steht, darf das Spiel nicht
    /// ändern
    fn blow_spray(&mut self) {
        if self.dt <= 0.0 || self.fx.muted {
            return;
        }
        let ahead = (self.cam.target - self.cam.pos).xz().normalize_or(Vec2::NEG_Y);
        let mid = self.cam.pos.xz() + ahead * NEAR * 0.6;
        let mut dice = Rng(((self.lead + self.time) * 240.0) as u64);
        let mut found = vec![];
        for _ in 0..TRIES {
            let p = mid + Vec2::new(dice.range(-NEAR, NEAR), dice.range(-NEAR, NEAR));
            let Some((at, wind)) = self.pools.crest(p) else { continue };
            if wind.length() < SPRAY || (at.y - self.cam.pos.y).abs() > NEAR {
                return;
            }
            found.push((at, wind));
            if found.len() >= MOST {
                break;
            }
        }
        for (at, wind) in found {
            let much = ((wind.length() - SPRAY) / 12.0).clamp(0.1, 1.0);
            self.puff(&drops(at, wind), (6.0 + 22.0 * much) as u32);
            self.puff(&veil(at, wind, much), (1.0 + 3.0 * much) as u32);
        }
    }
}
/// Tropfen, die der Wind vom Kamm schlägt
fn drops(at: Vec3, wind: Vec2) -> FxDesc {
    FxDesc {
        kind: "gischt".into(),
        pos: at,
        area: Vec3::new(1.1, 0.12, 1.1),
        vel: Vec3::new(wind.x * 0.45, 1.6, wind.y * 0.45),
        spread: 1.1,
        size: 0.012,
        life: 0.8,
        gravity: 9.0,
        drag: 0.6,
        wind: 0.5,
        color: [0.92, 0.97, 1.0, 0.55],
        ..Default::default()
    }
}
/// Schleier aus feinem Wasserstaub
fn veil(at: Vec3, wind: Vec2, much: f32) -> FxDesc {
    FxDesc {
        pos: at + Vec3::Y * 0.2,
        area: Vec3::new(1.2, 0.15, 1.2),
        vel: Vec3::new(wind.x * 0.4, 0.7, wind.y * 0.4),
        spread: 0.5,
        size: 0.35,
        grow: 4.0,
        life: 1.3,
        gravity: 0.6,
        drag: 0.9,
        wind: 0.9,
        color: [0.86, 0.92, 0.97, 0.05 + 0.09 * much],
        ..Default::default()
    }
}
