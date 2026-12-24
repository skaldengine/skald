//! Wie ein Teil bearbeitet ist und was die Zeit mit ihm gemacht hat. Jede Fläche geht hier hindurch: Sie wird uneben,
//! ihre Kanten brechen aus, und die Farben der Ecken sagen dem Material, wo es blank, dunkel oder bemoost ist.
use glam::Vec3;
use skald_asset::make::{fbm3, st};

#[derive(Clone, Copy, Debug)]
pub struct Cut {
    /// Rundung der Kanten in Metern
    pub round: f32,
    /// So weit schwankt die Fläche, in Metern
    pub rough: f32,
    /// So tief brechen Kanten aus, in Metern
    pub chip: f32,
    /// Längste Kante eines Vierecks
    pub cell: f32,
    /// Vielfaches von `cell` je Achse, damit Wellblech nur quer zu den Wellen fein ist
    pub tight: Vec3,
    /// Fasern laufen am Teil entlang
    pub grain: bool,
    /// Wie gern Moos darauf wächst. Darüber steuert die Maske die zweite Lage, sonst zeigt sie blanke Kanten
    pub moss: f32,
    /// Wie weit Kanten blank gerieben sind, wo kein Moos wächst
    pub bare: f32,
}
/// Was an einer Stelle herauskommt
pub struct Skin {
    /// Verschiebung nach außen
    pub lift: f32,
    /// Himmelslicht, Schnee, Zufall, Maske der zweiten Lage
    pub color: [f32; 4],
}
impl Cut {
    pub const fn round(self, round: f32) -> Self {
        Self { round, ..self }
    }
    pub const fn rough(self, rough: f32) -> Self {
        Self { rough, ..self }
    }
    pub const fn cell(self, cell: f32) -> Self {
        Self { cell, ..self }
    }
    pub const fn tight(self, x: f32, y: f32, z: f32) -> Self {
        Self { tight: Vec3::new(x, y, z), ..self }
    }
    pub const fn moss(self, moss: f32) -> Self {
        Self { moss, ..self }
    }
    /// Ohne Fasern: Hirnholz, Platten
    pub const fn dull(self) -> Self {
        Self { grain: false, ..self }
    }
    /// `at`: Stelle am Teil, um seinen Zufall verschoben. `up`: wie weit die Fläche nach oben zeigt. `low`: 1 am Boden,
    /// 0 darüber. `edge`: 1 auf einer Kante
    pub fn skin(&self, at: Vec3, up: f32, low: f32, edge: f32, tone: f32) -> Skin {
        // Kleinere Wellen, als die Vierecke tragen, ergäben nur Zacken
        let wave = (self.cell * 6.0).max(0.03);
        let (a, b) = (fbm3(at / wave, 3, 11), fbm3(at / (wave * 0.4) + 5.0, 2, 13));
        let torn = edge * st(0.0, 0.55, fbm3(at / (wave * 0.7) + 9.0, 3, 17));
        let lift = self.rough * (0.65 * a + 0.35 * b - 0.3) - self.chip * torn;
        let mask = if self.moss > 0.0 {
            let damp = 0.8 * up.max(0.0) + 0.55 * low + 0.6 * fbm3(at * 2.1 + 3.0, 4, 19);
            self.moss * st(0.35, 0.95, damp)
        } else {
            self.bare * edge * st(-0.45, 0.35, fbm3(at / (wave * 0.8) + 2.0, 3, 23))
        };
        let light = (0.90 + 0.10 * st(-0.5, 0.2, b) - 0.25 * torn) * (1.0 - 0.28 * low);
        Skin { lift, color: [light, 0.0, (tone + 0.12 * a).clamp(0.0, 1.0), mask.clamp(0.0, 1.0)] }
    }
}
