//! Abschnitt `[beast]` einer Figur: welche Knochen was sind und wie sich das Tier bewegt. Fast alles davon findet
//! `find.rs` am Skelett selbst heraus.
use anyhow::{Result, bail};
use glam::Vec3;
use serde::Deserialize;

/// Bauart: bestimmt Gangarten, Haltung von Hals und Schwanz, Beweglichkeit des Rückens
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Wolf, Hund, Fuchs: Kreuzgalopp, weicher Rücken
    #[default]
    Dog,
    /// Pferd, Hirsch, Rind: steifer Rücken, hoher Hals, Kopf nickt im Schritt
    Horse,
    /// Tiger, Katze: Passgang, langer Schritt, sehr weicher Rücken
    Cat,
    /// Spinnen und Käfer: sechs, acht und mehr Beine
    Insect,
    /// Vögel am Boden: zwei Beine, der Kopf bleibt beim Schritt stehen
    Bird,
}

/// Ein Bein, von oben nach unten: zwei oder drei Knochen und der Fuß
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegDesc {
    pub bones: Vec<String>,
    /// Schulterblatt darüber
    pub girdle: Option<String>,
}
/// Sattel: wo ein Reiter sitzt
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatDesc {
    pub bone: String,
    /// Sitzfläche von diesem Knochen aus, Meter bei Größe 1
    pub at: Vec3,
    /// Seitlicher Abstand und Tiefe der Steigbügel unter der Sitzfläche
    #[serde(default = "stirrup")]
    pub stirrup: [f32; 2],
    /// Knochen, an denen die Zügel enden: links, rechts. Die Hände des Reiters nehmen sie mit
    pub reins: Option<[String; 2]>,
}
fn stirrup() -> [f32; 2] {
    [0.36, 0.72]
}
/// Flügel: Das Tier kann fliegen, sobald ein Skript `e.flying = true` setzt
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingsDesc {
    /// Knochen von der Schulter nach außen
    pub left: Vec<String>,
    pub right: Vec<String>,
    /// Schläge je Sekunde. Ohne Angabe folgen sie aus der Länge: große Flügel schlagen langsam
    pub beat: Option<f32>,
    /// So weit klappt jeder Knochen am Boden nach hinten (+) oder vorn (−), Grad gegen den davor
    #[serde(default = "fold")]
    pub fold: Vec<f32>,
}
fn fold() -> Vec<f32> {
    vec![72.0, -146.0, 152.0]
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BeastDesc {
    pub kind: Kind,
    /// Becken bis Brust
    pub spine: Vec<String>,
    /// Erster Halswirbel bis vor den Kopf
    pub neck: Vec<String>,
    pub head: Option<String>,
    pub jaw: Option<String>,
    pub ears: Vec<String>,
    pub tail: Vec<String>,
    pub legs: Vec<LegDesc>,
    /// Ab so vielen m/s wird getrabt, gekantert, galoppiert. Fehlt etwas, folgt es aus der Beinlänge
    pub trot: Option<f32>,
    pub canter: Option<f32>,
    pub gallop: Option<f32>,
    /// Aufgenommene Gangarten: Namen aus `anims/`. Ohne Angabe die, die walk, trot, canter, run oder gallop heißen
    pub gaits: Option<Vec<String>>,
    /// Wie weit sich der Rücken im Galopp krümmt, 1 = üblich für die Bauart
    pub flex: f32,
    /// Hals beim Stehen und beim Rennen anheben, Grad
    pub carry: [f32; 2],
    /// Schwanz im Stehen anheben, Grad gegenüber der Ruhelage
    pub tail_lift: f32,
    /// Halbe Länge des Leibs für Zusammenstöße, Meter bei Größe 1. 0 = aus dem Skelett
    pub long: f32,
    pub seat: Option<SeatDesc>,
    /// So tief liegt es im Wasser, von den Hufen zum Spiegel in Hüfthöhen. 0 = es schwimmt nicht, sondern geht auf dem
    /// Grund. Ohne Angabe schwimmen Pferde, Hunde und Katzen
    pub swim: Option<f32>,
    pub wings: Option<WingsDesc>,
}
impl Default for BeastDesc {
    fn default() -> Self {
        Self {
            kind: Kind::Dog,
            spine: vec![],
            neck: vec![],
            head: None,
            jaw: None,
            ears: vec![],
            tail: vec![],
            legs: vec![],
            trot: None,
            canter: None,
            gallop: None,
            gaits: None,
            flex: 1.0,
            carry: [0.0; 2],
            tail_lift: 0.0,
            long: 0.0,
            seat: None,
            swim: None,
            wings: None,
        }
    }
}
impl BeastDesc {
    pub fn check(&self) -> Result<()> {
        let at: Vec<f32> = [self.trot, self.canter, self.gallop].into_iter().flatten().collect();
        if at.iter().any(|v| *v <= 0.0) || at.windows(2).any(|w| w[0] >= w[1]) {
            bail!("[beast]: trot, canter and gallop are speeds in m/s, each higher than the one before");
        }
        if self.swim.is_some_and(|v| !(0.0..=4.0).contains(&v)) {
            bail!("[beast]: swim is how deep it lies in the water in hip heights, from 0 (it cannot swim) to 4");
        }
        if self.wings.as_ref().is_some_and(|w| w.left.is_empty() || w.left.len() != w.right.len()) {
            bail!("[beast.wings]: left and right need the same number of bones, from the shoulder to the tip");
        }
        if self.wings.as_ref().and_then(|w| w.beat).is_some_and(|b| b <= 0.0) {
            bail!("[beast.wings]: beat is the number of strokes per second and has to be above 0");
        }
        Ok(())
    }
}
