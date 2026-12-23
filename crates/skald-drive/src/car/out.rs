//! Was ein Schritt nach außen meldet: für Klang, Spuren, Staub, Funken, Rütteln und Anzeigen.
use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelOut {
    pub touching: bool,
    pub at: Vec3,
    pub normal: Vec3,
    pub load: f32,
    /// Größte Kraft, die der Reifen hier halten könnte
    pub most: f32,
    /// Schlupf bezogen auf den besten, ab 1 rutscht er
    pub slip: f32,
    /// Schräglauf in Grad
    pub angle: f32,
    /// So schnell gleitet der Gummi über den Boden, m/s, und wohin
    pub slide: f32,
    pub flow: Vec3,
    pub surface: u8,
    pub wet: f32,
    /// Anteil der Haftung, den stehendes Wasser gerade nimmt: Aquaplaning
    pub float: f32,
    pub who: u32,
    /// Kraft des Reifens auf das Auto, N
    pub force: Vec3,
    /// Schlag aus der Straße: Änderung der Einfederung, m/s
    pub kick: f32,
}
/// Die Karosserie schleift
#[derive(Clone, Copy, Debug, Default)]
pub struct Scrape {
    pub at: Vec3,
    pub normal: Vec3,
    pub vel: Vec3,
    pub force: f32,
    pub surface: u8,
}
#[derive(Clone, Debug, Default)]
pub struct Out {
    pub wheels: [WheelOut; 4],
    pub scrape: Option<Scrape>,
    /// Härtester Aufprall der Karosserie auf den Boden in diesem Schritt, m/s
    pub hit: f32,
    /// Beschleunigung in g, Achsen des Autos
    pub g: Vec3,
    /// Moment des Motors, Anteil vom größten, negativ im Schub
    pub load: f32,
    pub throttle: f32,
    pub brake: f32,
    /// ABS regelt, Schlupfregelung regelt, 0 bis 1
    pub abs: f32,
    pub traction: f32,
    /// Rückstellmoment in der Lenkung, Nm
    pub align: f32,
    /// Gerade geschaltet, Begrenzer, Ladedruck abgeblasen
    pub shifted: bool,
    pub cut: bool,
    pub blow: bool,
    /// Der Zustand war zerstört: Es steht wieder dort, wo es zuletzt heil war
    pub mended: bool,
}
impl Out {
    pub(super) fn begin(&mut self) {
        let wheels = self.wheels.map(|w| WheelOut { surface: w.surface, ..Default::default() });
        *self = Self { wheels, throttle: self.throttle, ..Default::default() };
    }
}
