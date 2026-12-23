//! Wie ein Bild entwickelt wird: Belichtung, Farben, Streulicht des Objektivs. Teile von `[env]`.
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Figur, deren Helligkeit mit der ihres Hintergrunds verglichen wird
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    pub id: u32,
    pub foot: Vec3,
    pub head: Vec3,
    /// Halbe Breite des Leibs in Metern
    pub radius: f32,
}

/// `[env.meter]`: Belichtungsautomatik. Sie stellt einen Faktor ein, der zu `exposure` dazukommt
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Meter {
    /// 0 = feste Belichtung, 1 = jedes Bild wird gleich hell
    pub strength: f32,
    /// Grenzen des Faktors
    pub min: f32,
    pub max: f32,
    /// Obere Grenze, solange die Kamera in einem Innenraum steht
    pub indoor: f32,
    /// Wie schnell sie sich an Helles und an Dunkles gewöhnt (je Sekunde)
    pub to_light: f32,
    pub to_dark: f32,
    /// Dunkelster und hellster Anteil des Bildes, der nicht mitzählt
    pub skip: [f32; 2],
    /// Gewicht der neun Felder des Bildes, zeilenweise von oben links
    pub zones: [f32; 9],
}
impl Default for Meter {
    fn default() -> Self {
        Self {
            strength: 0.55,
            min: 0.72,
            max: 1.62,
            indoor: 8.0,
            to_light: 3.2,
            to_dark: 1.3,
            skip: [0.05, 0.03],
            zones: [0.55, 0.75, 0.55, 0.75, 1.0, 0.75, 0.55, 0.75, 0.55],
        }
    }
}

/// `[env.regions]`: eigene Belichtung für helle und dunkle Gegenden, in Blendenstufen
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Regions {
    /// So weit dürfen helle Gegenden dunkler und dunkle heller werden
    pub highlights: f32,
    pub shadows: f32,
    /// Feine Unterschiede: 1 = wie sie sind, mehr = griffiger
    pub detail: f32,
}
impl Default for Regions {
    fn default() -> Self {
        Self { highlights: 0.6, shadows: 0.6, detail: 1.0 }
    }
}

/// Tönung eines Helligkeitsbereichs
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Tone {
    pub color: [f32; 3],
    /// Helligkeit in Blendenstufen
    pub stops: f32,
    pub saturation: f32,
}
impl Default for Tone {
    fn default() -> Self {
        Self { color: [1.0; 3], stops: 0.0, saturation: 1.0 }
    }
}

/// `[env.grade]`: Farbstimmung
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Grade {
    /// Wie an einer Kamera in Kelvin: 6500 = neutral, mehr = wärmer
    pub temperature: f32,
    /// -1 = grün, 1 = magenta
    pub tint: f32,
    pub shadows: Tone,
    pub mids: Tone,
    pub highlights: Tone,
    /// Wo Schatten enden und Lichter beginnen, in Blendenstufen um mittleres Grau
    pub split: [f32; 2],
    /// Sättigung nur für blasse Farben, 0 = aus
    pub vibrance: f32,
    /// Kurven durch Punkte [hinein, heraus], je 0 bis 1. Leer = gerade
    pub curve: Vec<[f32; 2]>,
    pub red: Vec<[f32; 2]>,
    pub green: Vec<[f32; 2]>,
    pub blue: Vec<[f32; 2]>,
    /// Farbtabelle aus `luts/<name>.cube`, leer = keine
    pub lut: String,
    pub lut_strength: f32,
    /// Zweite Tabelle, zu der eine Überblendung unterwegs ist, und wie weit. Setzt nur das Programm
    #[serde(skip)]
    pub next: Option<(String, f32)>,
}
impl Default for Grade {
    fn default() -> Self {
        Self {
            temperature: 6500.0,
            tint: 0.0,
            shadows: Tone::default(),
            mids: Tone::default(),
            highlights: Tone::default(),
            split: [-2.5, 1.5],
            vibrance: 0.0,
            curve: vec![],
            red: vec![],
            green: vec![],
            blue: vec![],
            lut: String::new(),
            lut_strength: 1.0,
            next: None,
        }
    }
}

/// `[env.glare]`: Licht, das im Objektiv streut
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Glare {
    /// Anteil des Lichts, der sich um helle Stellen verteilt
    pub bloom: f32,
    /// 0 = eng, 1 = weit
    pub spread: f32,
    /// Staub und Schlieren auf der Linse, sichtbar im Gegenlicht
    pub dirt: f32,
    /// Spiegelbilder heller Lichter zwischen den Linsen
    pub flares: f32,
    /// Waagerechte Streifen wie bei anamorphen Objektiven
    pub streak: f32,
    pub streak_color: [f32; 3],
}
impl Default for Glare {
    fn default() -> Self {
        Self { bloom: 0.075, spread: 0.62, dirt: 0.0, flares: 0.0, streak: 0.0, streak_color: [0.45, 0.65, 1.0] }
    }
}

/// `[camera.lens]`, `cam.lens`: was die Unschärfe formt
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Lens {
    /// Lamellen der Blende: 0 = rund, 5 bis 9 = Vieleck
    pub blades: u32,
    /// Drehung des Vielecks in Grad
    pub turn: f32,
    /// Zum Bildrand hin werden Unschärfekreise zu Katzenaugen, 0 bis 1
    pub cats_eye: f32,
    /// Anamorphes Objektiv: Kreise so viel schmaler als hoch, 1 = rund
    pub squeeze: f32,
    /// Größter Unschärfekreis als Anteil der Bildhöhe (Radius), bei Blende 1
    pub blur: f32,
    /// Blendenzahl eines Vollformat-Objektivs. Größer als 0: ersetzt `aperture`
    pub fstop: f32,
}
impl Default for Lens {
    fn default() -> Self {
        Self { blades: 0, turn: 0.0, cats_eye: 0.35, squeeze: 1.0, blur: 0.018, fstop: 0.0 }
    }
}
impl Lens {
    /// Radius des Unschärfekreises als Anteil der Bildhöhe für sehr Fernes, und der größte erlaubte.
    /// `fov`: senkrechter Blickwinkel in Grad, `focus`: Schärfeebene in Metern
    pub fn blur(&self, aperture: f32, fov: f32, focus: f32) -> [f32; 2] {
        let most = self.blur.clamp(0.0, 0.05);
        if self.fstop <= 0.0 {
            // Ganz Nahes darf doppelt so unscharf werden wie die Ferne
            return [aperture.max(0.0) * most, most * (aperture * 2.0).clamp(0.0, 1.0)];
        }
        // Dünne Linse: Radius = f² / (2 · N · (s − f)), Bildhöhe 24 mm
        const HIGH: f32 = 0.024;
        let f = HIGH * 0.5 / (fov.to_radians() * 0.5).tan();
        [f * f / (2.0 * self.fstop * (focus - f).max(0.05)) / HIGH, 0.05]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_portrait_lens_blurs_the_distance() {
        // 85 mm bei f/1.8 auf 2 m: Kreis von rund 2 mm Durchmesser auf 24 mm Höhe
        let l = Lens { fstop: 1.8, ..Default::default() };
        let r = l.blur(0.0, 16.07, 2.0)[0];
        assert!((r - 0.0437).abs() < 0.002, "{r}");
        assert_eq!(Lens::default().blur(0.0, 50.0, 4.0), [0.0, 0.0]);
    }
}
