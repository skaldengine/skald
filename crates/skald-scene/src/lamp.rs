//! `[[light]]` und `light = {…}` an einem Ding: Form, Farbe, Stärke, Verlauf und wen sie beleuchtet.
use super::Curve;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Shape;
use std::{collections::BTreeSet, f32::consts::PI};

/// Form der Lampe
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Point,
    Spot,
    Rect,
    Disc,
    Tube,
    /// Die leuchtenden Teile des Modells, an dem sie hängt
    Mesh,
}
/// Maß für `power`
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    /// Beleuchtung in einem Meter Abstand, 1 entspricht 10 Candela
    #[default]
    Power,
    /// Lichtstrom in Lumen, wie er auf Glühlampen steht
    Lm,
    /// Lichtstärke in Candela
    Cd,
    /// Leuchtdichte der Fläche in Candela je m²
    Nits,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LightDesc {
    pub kind: Kind,
    /// In 2D zwei Zahlen, die dritte ist dort die Höhe vor der Ebene
    #[serde(deserialize_with = "skald_2d::de::point")]
    pub pos: Vec3,
    /// Wohin sie leuchtet. An einem Ding dreht sich die Richtung mit ihm
    pub dir: Vec3,
    /// Statt `dir`: ein Punkt in der Welt, auf den sie zeigt
    pub target: Option<Vec3>,
    /// Drehung um die eigene Achse in Grad, für Flächen und Projektorbilder
    pub roll: f32,
    pub color: Option<[f32; 3]>,
    /// Farbtemperatur in Kelvin statt einer Farbe, `color` tönt sie dann. 0 = nur `color`
    pub kelvin: f32,
    pub power: Option<f32>,
    pub unit: Unit,
    /// Größe der Lichtquelle in Metern: größer = weichere Schatten
    pub radius: f32,
    pub range: f32,
    /// Kegel in Grad, von der Mitte zur Kante: bis `inner` volles Licht, ab `outer` keines
    pub inner: Option<f32>,
    pub outer: f32,
    /// Fläche: Breite und Höhe. Scheibe: Durchmesser. Röhre: Länge
    pub size: [f32; 2],
    /// Projektorbild oder Profil (`.ies`) aus `lights/`
    pub texture: String,
    /// Lichtkanäle 1 bis 8, leer = beleuchtet alles
    pub channels: Vec<u8>,
    /// Flächen: leuchtet nach vorn und hinten
    pub two_sided: bool,
    /// Die leuchtende Fläche selbst zeichnen. Ohne Angabe nur bei Flächen, Scheiben und Röhren
    pub visible: Option<bool>,
    pub shadow: bool,
    /// So nah an der Quelle wirft nichts Schatten, für Lampen in einem Gehäuse
    pub gap: f32,
    /// Stärke im Nebel, 0 = kein Lichtkegel
    pub fog: f32,
    pub flicker: f32,
    pub curve: Option<Curve>,
}
impl Default for LightDesc {
    fn default() -> Self {
        Self {
            kind: Kind::Point,
            pos: Vec3::Y,
            dir: Vec3::NEG_Y,
            target: None,
            roll: 0.0,
            color: None,
            kelvin: 0.0,
            power: None,
            unit: Unit::Power,
            radius: 0.15,
            range: 18.0,
            inner: None,
            outer: 35.0,
            size: [1.0, 1.0],
            texture: String::new(),
            channels: vec![],
            two_sided: false,
            visible: None,
            shadow: true,
            gap: 0.0,
            fog: 1.0,
            flicker: 0.0,
            curve: None,
        }
    }
}

impl LightDesc {
    /// Angaben, die nicht zusammenpassen. `at`: wo sie stehen, `carried`: hängt an einem Ding mit Modell, `pics`: alle
    /// Bilder in `lights/`
    pub fn check(&self, at: &str, carried: bool, pics: &BTreeSet<String>) -> Result<()> {
        ensure!(
            self.texture.is_empty() || pics.contains(&self.texture),
            "{at}: there is no picture lights/{}.png or .ies. Available: {pics:?}",
            self.texture
        );
        let mesh = self.kind == Kind::Mesh;
        ensure!(!mesh || carried, "{at}: kind = \"mesh\" only works in the light of an entity with a model");
        ensure!(
            !mesh || self.unit == Unit::Power,
            "{at}: a mesh light takes its strength from the material, remove unit"
        );
        ensure!(self.range > 0.0, "{at}: range has to be larger than 0");
        ensure!((1.0..179.0).contains(&self.outer), "{at}: outer has to be between 1 and 179 degrees");
        ensure!(self.dir.length() > 1e-4, "{at}: dir has no length");
        ensure!(self.size.iter().all(|s| *s > 0.0), "{at}: size has to be larger than 0");
        ensure!(
            self.kelvin == 0.0 || (1000.0..=20000.0).contains(&self.kelvin),
            "{at}: kelvin has to be between 1000 and 20000"
        );
        channels(&self.channels, at)?;
        self.curve.as_ref().map_or(Ok(()), |c| c.check(at))
    }
    /// Wert von `power`, wie er in der Szene steht
    pub fn strength(&self) -> f32 {
        self.power.unwrap_or(if self.kind == Kind::Mesh { 1.0 } else { 10.0 })
    }
    pub fn shape(&self) -> Shape {
        match self.kind {
            Kind::Point => Shape::Point,
            Kind::Spot => Shape::Spot,
            Kind::Rect => Shape::Rect,
            Kind::Disc => Shape::Disc,
            Kind::Tube => Shape::Tube,
            Kind::Mesh => Shape::Mesh,
        }
    }
    pub fn mask(&self) -> u8 {
        if self.channels.is_empty() { u8::MAX } else { bits(&self.channels) }
    }
    pub fn cone(&self) -> Option<[f32; 2]> {
        let on = self.kind == Kind::Spot || self.inner.is_some() && self.kind != Kind::Mesh;
        on.then(|| [self.inner.unwrap_or(self.outer * 0.6).min(self.outer), self.outer])
    }
    pub fn seen(&self) -> bool {
        self.visible.unwrap_or(matches!(self.kind, Kind::Rect | Kind::Disc | Kind::Tube))
    }
    /// Farbe mal Lichtstärke in Richtung der Achse
    pub fn light(&self) -> Vec3 {
        let own = match self.kind {
            _ if self.kelvin > 0.0 => [1.0; 3],
            Kind::Mesh => [1.0; 3],
            _ => [1.0, 0.45, 0.14],
        };
        let mut c = Vec3::from(self.color.unwrap_or(own));
        if self.kelvin > 0.0 {
            c *= black_body(self.kelvin);
        }
        if self.unit != Unit::Power {
            // Lumen und Candela meinen die Helligkeit fürs Auge
            c /= c.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(1e-3);
        }
        c * self.strength() * self.scale()
    }
    /// Umrechnung von `unit` in Beleuchtung bei einem Meter Abstand
    fn scale(&self) -> f32 {
        let [w, h] = self.size;
        let sides = if self.two_sided { 2.0 } else { 1.0 };
        let cd = match (self.unit, self.kind) {
            (Unit::Power, _) => return 1.0,
            (Unit::Cd, _) => 1.0,
            (Unit::Lm, Kind::Rect | Kind::Disc) => 1.0 / (PI * sides),
            (Unit::Lm, Kind::Tube) => 1.0 / (PI * PI),
            (Unit::Lm, _) => 1.0 / self.cone().map_or(4.0 * PI, solid),
            (Unit::Nits, Kind::Rect) => w * h,
            (Unit::Nits, Kind::Disc) => PI * w * w / 4.0,
            (Unit::Nits, Kind::Tube) => w * 2.0 * self.radius,
            (Unit::Nits, _) => PI * self.radius * self.radius,
        };
        cd / 10.0
    }
}

/// Raumwinkel eines Kegels mit weichem Rand, gewichtet wie in lamp_shape.slang
fn solid([inner, outer]: [f32; 2]) -> f32 {
    let (a, b) = (outer.to_radians().cos(), inner.to_radians().cos());
    // Mittel von smoothstep² über den Rand: 13/35
    2.0 * PI * ((1.0 - b) + (b - a) * 13.0 / 35.0)
}
/// Kanäle als Bits
pub fn bits(c: &[u8]) -> u8 {
    c.iter().filter(|k| (1..=8).contains(*k)).fold(0, |m, k| m | 1 << (k - 1))
}
pub fn channels(c: &[u8], at: &str) -> Result<()> {
    ensure!(c.iter().all(|k| (1..=8).contains(k)), "{at}: channels are numbers from 1 to 8");
    Ok(())
}
/// Farbe eines glühenden Körpers, hellster Anteil 1. Näherung der Planckschen Kurve nach Kang u. a. 2002
pub fn black_body(t: f32) -> Vec3 {
    let k = 1000.0 / t.clamp(1000.0, 20000.0);
    let x = if t < 4000.0 {
        ((-0.2661239 * k - 0.2343589) * k + 0.8776956) * k + 0.179910
    } else {
        ((-3.0258469 * k + 2.1070379) * k + 0.2226347) * k + 0.240390
    };
    let y = if t < 2222.0 {
        ((-1.1063814 * x - 1.3481102) * x + 2.1855583) * x - 0.2021968
    } else if t < 4000.0 {
        ((-0.9549476 * x - 1.3741859) * x + 2.0913702) * x - 0.1674887
    } else {
        ((3.081758 * x - 5.8733867) * x + 3.7511300) * x - 0.3700148
    };
    let (u, w) = (x / y, (1.0 - x - y) / y);
    let c = Vec3::new(
        3.2404542 * u - 1.5371385 - 0.4985314 * w,
        -0.969266 * u + 1.8760108 + 0.041556 * w,
        0.0556434 * u - 0.2040259 + 1.0572252 * w,
    );
    c.max(Vec3::ZERO) / c.max_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colour_temperature_looks_right() {
        let (warm, white, blue) = (black_body(1900.0), black_body(6500.0), black_body(12000.0));
        assert!(warm.x == 1.0 && warm.y < 0.5 && warm.z < 0.05, "{warm}");
        assert!(white.min_element() > 0.93, "{white}");
        assert!(blue.z == 1.0 && blue.x < 0.75, "{blue}");
    }
    #[test]
    fn units_agree() {
        let lm = LightDesc { unit: Unit::Lm, power: Some(800.0), color: Some([1.0; 3]), ..Default::default() };
        assert!((lm.light().x - 800.0 / (4.0 * PI) / 10.0).abs() < 1e-3);
        // Dieselben Lumen im engen Kegel sind heller
        let spot = LightDesc { kind: Kind::Spot, outer: 20.0, ..lm.clone() };
        assert!(spot.light().x > lm.light().x * 20.0);
        let rect = LightDesc { kind: Kind::Rect, size: [2.0, 0.5], unit: Unit::Nits, power: Some(500.0), ..lm };
        assert!((rect.light().x - 50.0).abs() < 1e-3);
    }
}
