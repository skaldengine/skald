//! `[belts]`: Ketten statt Räder. Jedes der vier Räder ist dann eine halbe Kette.
use crate::belt::Shape;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Das Rad, um das die Kette an einem Ende läuft
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EndDesc {
    /// Achse: nach hinten und über dem Boden, m
    pub at: [f32; 2],
    pub radius: f32,
    #[serde(default)]
    pub model: String,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BeltsDesc {
    /// So schnell dreht es sich auf der Stelle, Grad je Sekunde
    pub turn: f32,
    /// So viel Kraft setzt die Lenkung höchstens je Kette ein, kN
    pub force: f32,
    /// Laufrollen je Seite und ihr Modell, die Achse entlang x, außen +x
    pub rollers: u32,
    #[serde(default)]
    pub roller: String,
    /// Glieder je Kette und das Modell von einem: Es liegt flach, die Lauffläche unten im Ursprung, entlang z
    pub links: u32,
    #[serde(default)]
    pub link: String,
    pub front: EndDesc,
    pub rear: EndDesc,
}
/// Mehr Dinge je Kette sind zu viel für ein Bild
const MOST: u32 = 160;

impl BeltsDesc {
    /// `reach`: So weit vor und hinter der Mitte liegt die Kette noch auf
    pub(super) fn check(&self, reach: f32) -> Result<()> {
        ensure!((2.0..=180.0).contains(&self.turn), "belts.turn is in degrees per second, 2 to 180");
        ensure!(self.force > 0.0, "belts.force is in kN and has to be above 0");
        ensure!((2..=20).contains(&self.rollers), "belts.rollers is the number of road wheels on each side, 2 to 20");
        ensure!((8..=MOST).contains(&self.links), "belts.links is the number of links in one belt, 8 to {MOST}");
        for (n, e, out) in [("front", &self.front, -self.front.at[0]), ("rear", &self.rear, self.rear.at[0])] {
            ensure!(
                e.radius > 0.03 && e.at[1] >= e.radius,
                "belts.{n}: radius is in metres and at[1] at least as much"
            );
            ensure!(
                out > reach + 0.05,
                "belts.{n}.at[0] has to be further out than the belt lies on the ground, which is wheelbase ({reach})"
            );
        }
        Ok(())
    }
    /// Unterseite einer halben Kette von ihrer Mitte aus. `reach` wie oben
    pub fn shape(&self, front: bool, reach: f32) -> Shape {
        let e = if front { &self.front } else { &self.rear };
        Shape { half: reach * 0.5, nose: [e.at[0].abs() - reach, e.at[1] - e.radius], ahead: front }
    }
}
