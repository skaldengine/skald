//! Wie eine Figur gerade steht: worauf, ob sie rutscht, welcher Schwung sie mitnimmt und wie ihr Körper Stufen abfedert.
use super::Char;
use crate::{anim::spring, phys::Build};
use glam::Vec3;

#[derive(Clone, Debug)]
pub struct Stance {
    /// Ding unter den Füßen, 0 = Gelände oder Luft
    pub on: u32,
    /// Normale der Fläche, auf der sie steht
    pub normal: Vec3,
    /// Zu steil zum Stehen: es geht abwärts
    pub sliding: bool,
    /// Stand sie im letzten Bild? Anders als `grounded` ändert das kein Skript.
    pub stood: bool,
    /// Ein Tier, das im Wasser liegt, statt auf dem Grund zu stehen
    pub float: bool,
    /// Sie fliegt: Ihre Geschwindigkeit gilt auch senkrecht, und nichts zieht sie hinab
    pub fly: bool,
    /// Schwung in m/s, den sie nicht selbst macht: abrutschen, von einer Plattform abspringen
    pub push: Vec3,
    /// Geschwindigkeit der Plattform unter ihr
    pub ride: Vec3,
    /// Messpunkt für Aufstiege, folgt ihr wie an einem Seil
    pub rope: Vec3,
    /// Ort nach dem letzten Bild. Weicht er stark ab, hat ein Skript sie versetzt.
    pub last: Vec3,
    /// So viel höher als `pos` ist der sichtbare Körper, dazu die Geschwindigkeit, mit der sich das ändert
    pub ease: f32,
    pub ease_v: f32,
    /// Sekunden ohne Fortkommen, und wie lange sie gerade klettern darf
    pub stuck: f32,
    pub climb: f32,
}
impl Default for Stance {
    fn default() -> Self {
        Self {
            on: 0,
            normal: Vec3::Y,
            sliding: false,
            stood: true,
            float: false,
            fly: false,
            push: Vec3::ZERO,
            ride: Vec3::ZERO,
            rope: Vec3::ZERO,
            last: Vec3::ZERO,
            ease: 0.0,
            ease_v: 0.0,
            stuck: 0.0,
            climb: 0.0,
        }
    }
}
impl Stance {
    /// Federung des Körpers in 1/s. Er hinkt damit um 2 / RATE Sekunden nach.
    pub const RATE: f32 = 22.0;
    /// Beginn eines Bildes. Nach einem Ortswechsel zählt nichts von früher.
    pub fn settle(&mut self, at: Vec3, size: f32) {
        if self.last.distance(at) > size.max(0.5) {
            (self.rope, self.ease, self.ease_v, self.push) = (at, 0.0, 0.0, Vec3::ZERO);
        }
    }
    /// Von einer Plattform mitgenommen
    pub fn shift(&mut self, d: Vec3) {
        self.rope += d;
        self.last += d;
    }
    /// Der Körper macht einen Sprung in der Höhe nicht mit, sondern holt ihn weich ein. `aim`: so viel höher als `pos`
    /// soll er sein, weil gleich eine Stufe kommt
    pub fn soften(&mut self, jump: f32, aim: f32, most: f32, dt: f32) {
        let mut off = (self.ease - jump).clamp(-most, most) - aim;
        spring(&mut off, &mut self.ease_v, Self::RATE, dt);
        self.ease = off + aim;
    }
}
impl Char {
    /// Höchste Stufe in Metern bei Größe `scale`
    pub fn step(&self, scale: f32) -> f32 {
        (self.desc.step.min(self.desc.height * 0.4) * scale).max(0.0)
    }
    /// So tief hängen die Füße eines schwimmenden Tiers unter dem Wasserspiegel. `None`: schwimmt nicht
    pub fn draft(&self, scale: f32) -> Option<f32> {
        self.anim.rig.beast.as_ref().filter(|p| p.swim > 0.0).map(|p| p.swim * scale)
    }
    pub fn build(&self, id: u32, scale: f32) -> Build {
        Build {
            id,
            radius: self.desc.radius * scale,
            height: self.desc.height * self.low * scale,
            foot: self.step(scale) + 0.02,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn body_catches_up_softly() {
        let mut s = Stance::default();
        let mut top = 0.0f32;
        let mut old = 0.0;
        // Treppe mit sechs Stufen je Sekunde: der Körper ruckt nie weiter als 4 cm je Bild
        for k in 0..240 {
            let jump = if k % 10 == 0 && k < 120 { 0.18 } else { 0.0 };
            s.soften(jump, 0.0, 0.5, 1.0 / 60.0);
            let y = (k / 10).min(11) as f32 * 0.18 + 0.18 + s.ease;
            top = top.max((y - old).abs());
            old = y;
        }
        assert!(top < 0.04, "{top}");
        assert!(s.ease.abs() < 1e-3);
    }
}
