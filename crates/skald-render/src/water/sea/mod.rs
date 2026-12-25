//! Das offene Meer: Seegang, der aus dem Wind entsteht, von hundert Metern Länge bis zu einer Handbreit. Was höher als
//! ein Kräuseln ist, rechnen Spiel und Karte aus derselben Liste von Wellen, siehe `wind.rs`. Nur wer den Schlüssel
//! `sea` benutzt, zahlt dafür.
mod field;
mod shelf;
mod wind;

pub use shelf::{Shelf, calm, ground};
pub use wind::{Bin, SEA_EDGE, Start};

use field::Field;
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Kante des Meeres ohne `size`, in Metern
pub const SEA_SIZE: f32 = 40_000.0;

/// `sea = {}`: Der Wind macht die Wellen
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SeaDesc {
    /// m/s. Ohne Angabe der Wind des Wetters, sonst der aus `[env]`
    pub wind: Option<f32>,
    /// Wohin er weht, in Grad wie `sun_angle`: 0 = +x, 90 = +z
    pub dir: Option<f32>,
    /// Anlauf des Windes in Kilometern: 5 = Bucht, 200 = offenes Meer
    pub fetch: f32,
    /// So viele Sekunden braucht das Meer, bis es einem neuen Wind zum größten Teil folgt
    pub delay: f32,
    /// Wie weit die Kämme zusammenlaufen: 0 = runde Hügel, 1 = so spitz, wie es geht
    pub sharp: f32,
}
impl Default for SeaDesc {
    fn default() -> Self {
        Self { wind: None, dir: None, fetch: 200.0, delay: 60.0, sharp: 0.85 }
    }
}

/// Was ein Skript statt des Wetters gelten lässt: Wind, Richtung und wie träge das Meer dorthin geht
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Wish {
    wind: f32,
    dir: Option<f32>,
    ease: f32,
}
/// Alles, woraus ein Meer zu einer Zeit wieder entsteht
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeaKept {
    wind: Option<Vec2>,
    wish: Option<Wish>,
}
impl SeaKept {
    /// Gilt gerade der Wind eines Skripts? Sonst macht ihn das Wetter, und der Seegang findet sich von selbst
    pub fn is_called(&self) -> bool {
        self.wish.is_some()
    }
}
/// Der Seegang einer Szene
#[derive(Clone)]
pub struct Sea {
    pub desc: SeaDesc,
    /// Wind, aus dem die Wellen gerade bestehen, m/s. `None`: noch kein Bild lang
    wind: Option<Vec2>,
    wish: Option<Wish>,
    /// Wofür `start` gerechnet ist: Wind in Stufen, die niemand sieht
    form: Option<[i32; 2]>,
    pub start: Arc<Start>,
    turn: f32,
    field: Field,
}
impl Sea {
    pub fn new(desc: SeaDesc) -> Self {
        let desc = SeaDesc { sharp: desc.sharp.clamp(0.0, 1.0), ..desc };
        let start = Arc::new(Start::new(0.0, Vec2::X, 1000.0, desc.sharp));
        Self { desc, wind: None, wish: None, form: None, start, turn: -1.0, field: Field::default() }
    }
    pub fn keep(&self) -> SeaKept {
        SeaKept { wind: self.wind, wish: self.wish }
    }
    pub fn go_back(&mut self, k: &SeaKept) {
        (self.wind, self.wish) = (k.wind, k.wish);
    }
    /// In etwa `seconds` weht es so. `None`: wieder wie in der Szene
    pub fn call(&mut self, wind: Option<f32>, dir: Option<f32>, seconds: f32) {
        self.wish = wind.map(|wind| Wish { wind, dir, ease: seconds.max(0.0) / 3.0 });
    }
    /// Wind, zu dem das Meer hinwächst. `air`: der des Wetters ohne Böen
    fn goal(&self, air: Vec2) -> Vec2 {
        let speed = self.wish.map(|w| w.wind).or(self.desc.wind).unwrap_or(air.length());
        let dir = self.wish.and_then(|w| w.dir).or(self.desc.dir);
        let dir = dir.map_or_else(|| air.normalize_or(Vec2::X), |a| Vec2::from_angle(a.to_radians()));
        dir * speed.clamp(0.0, wind::GALE)
    }
    /// Gab es für dieses Meer schon einen Wind?
    pub fn is_blown(&self) -> bool {
        self.wind.is_some()
    }
    /// Ein Bild weiter
    pub fn blow(&mut self, air: Vec2, dt: f32) {
        let goal = self.goal(air);
        let ease = self.wish.map_or(self.desc.delay, |w| w.ease);
        self.wind = Some(match self.wind {
            Some(w) if ease > 0.0 && w.distance(goal) > 0.01 => w + (goal - w) * (1.0 - (-dt / ease).exp()),
            _ => goal,
        });
    }
    /// Wellen zur Zeit `t`. Dieselbe Zeit und derselbe Wind geben überall dasselbe Meer
    pub fn at_time(&mut self, t: f32) {
        let w = self.wind.unwrap_or_default();
        let form =
            [(w.length().max(0.5).ln() * 250.0).round() as i32, (w.to_angle().to_degrees() * 4.0).round() as i32];
        let turn = (t as f64 / wind::ROUND).rem_euclid(1.0) as f32;
        let same = self.form == Some(form);
        if same && turn == self.turn {
            return;
        }
        if !same {
            let (speed, dir) = ((form[0] as f32 / 250.0).exp(), Vec2::from_angle((form[1] as f32 / 4.0).to_radians()));
            self.start = Arc::new(Start::new(speed, dir, self.desc.fetch * 1000.0, self.desc.sharp));
            self.form = Some(form);
        }
        self.turn = turn;
        self.field.fill(&self.start.bins, turn, self.desc.sharp);
    }
    /// Höhe über dem Ort `p`, Bewegung des Wassers dort und die Richtung nach oben. `deep`: Wassertiefe an einem Ort
    pub fn at(&self, p: Vec2, deep: impl Fn(Vec2) -> f32) -> (f32, Vec3, Vec3) {
        self.field.at(p, |q| calm(deep(q), self.start.height))
    }
    /// Verschiebung eines Teilchens, das in Ruhe bei `p` liegt, auf tiefem Wasser
    pub fn offset(&self, p: Vec2) -> Vec3 {
        self.field.offset(p)
    }
    /// Höhe und Strömung im Mittel über tiefem Wasser, für viele Zellen auf einmal. Die Strömung ist so gemessen, dass
    /// sie mal √(g / Tiefe) die einer Welle im Flachen ist
    pub fn quick(&self, p: Vec2) -> (f32, Vec2) {
        let (y, v) = self.field.quick(p);
        (y, v / self.start.beat.max(0.1))
    }
    pub fn most(&self) -> f32 {
        self.field.most()
    }
    /// 1 und mehr: Hier bricht gerade ein Kamm
    pub fn breaks(&self, p: Vec2) -> f32 {
        self.field.squeeze(p) / self.start.limit
    }
    /// Wind, aus dem die Wellen bestehen
    pub fn wind(&self) -> Vec2 {
        self.wind.unwrap_or_default()
    }
    /// Für das Bild
    pub fn view(&self) -> SeaView {
        SeaView {
            start: self.start.clone(),
            turn: self.turn.max(0.0),
            wind: self.wind(),
            sharp: self.desc.sharp,
            shelf: None,
            wakes: vec![],
        }
    }
}

/// Kielwasser eines Boots: seine Spur, das Neueste zuerst
#[derive(Clone, Debug)]
pub struct Trail {
    /// Breite des Rumpfs
    pub wide: f32,
    /// x, z, Fahrt in m/s und wie viele Sekunden es her ist
    pub points: Vec<[f32; 4]>,
}
/// Das Meer in einem Bild
#[derive(Clone, Debug)]
pub struct SeaView {
    pub start: Arc<Start>,
    pub turn: f32,
    pub wind: Vec2,
    pub sharp: f32,
    /// Ohne ihn ist es überall tief
    pub shelf: Option<Shelf>,
    pub wakes: Vec<Trail>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sea_follows_the_wind_slowly_and_goes_back() {
        let mut s = Sea::new(SeaDesc { delay: 10.0, ..Default::default() });
        s.blow(Vec2::X * 5.0, 0.0);
        s.at_time(1.0);
        let low = s.start.height;
        let kept = s.keep();
        let before = s.at(Vec2::new(3.0, 4.0), |_| 1e4);
        (0..60).for_each(|_| s.blow(Vec2::X * 15.0, 0.1));
        s.at_time(7.0);
        assert!(s.wind().x > 8.0 && s.wind().x < 11.0 && s.start.height > low * 1.5, "{}", s.wind());
        s.go_back(&kept);
        s.at_time(1.0);
        assert_eq!(s.at(Vec2::new(3.0, 4.0), |_| 1e4), before);
    }
    #[test]
    fn a_script_may_call_a_storm() {
        let mut s = Sea::new(SeaDesc { wind: Some(4.0), dir: Some(90.0), ..Default::default() });
        s.blow(Vec2::X * 9.0, 0.1);
        assert!((s.wind() - Vec2::Y * 4.0).length() < 1e-3, "{}", s.wind());
        s.call(Some(20.0), None, 0.0);
        s.blow(Vec2::X * 9.0, 0.1);
        assert!((s.wind() - Vec2::Y * 20.0).length() < 1e-3, "{}", s.wind());
        s.call(None, None, 0.0);
        (0..100).for_each(|_| s.blow(Vec2::X * 9.0, 10.0));
        assert!((s.wind() - Vec2::Y * 4.0).length() < 0.02);
    }
    #[test]
    fn the_whole_table_may_be_empty() {
        let d: SeaDesc = serde_json::from_str("{}").unwrap();
        assert_eq!(d, SeaDesc::default());
        assert!(serde_json::from_str::<SeaDesc>(r#"{"speed": 3}"#).is_err());
    }
}
