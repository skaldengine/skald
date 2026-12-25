//! Licht, Wetter und Bildstimmung einer Szene.
use super::ContactDesc;
use super::{Glare, Grade, Meter, Regions};
use serde::{Deserialize, Serialize};

/// Stimmung einer Szene. Steht als Text in der Szenendatei und ist live änderbar.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Env {
    /// Himmelsrichtung und Höhe von Sonne oder Mond in Grad
    pub sun_angle: f32,
    pub sun_height: f32,
    pub sun_color: [f32; 3],
    pub sun_strength: f32,
    /// Scheinbare Größe in Grad: größer = weichere Schatten
    pub sun_size: f32,
    pub moon: bool,
    /// Helligkeit der Scheibe am Himmel. 0 = keine, etwa weil ein Himmelsbild sie schon zeigt
    pub sun_disc: f32,
    /// Fotografierter Himmel aus `skies/<name>.hdr`, leer = berechneter Himmel. Er liefert auch das Umgebungslicht
    pub sky_image: String,
    /// Himmelsbild um die Hochachse drehen, in Grad
    pub sky_turn: f32,
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub sky: f32,
    /// So hell sieht man den Himmel und den Dunst davor, gemessen an dem Licht, das er gibt
    pub sky_look: f32,
    /// 0 = im Freien, 1 = drinnen: Himmelslicht kommt nur noch dorthin, wo ein Strahl den Himmel findet
    pub indoor: f32,
    pub clouds: f32,
    pub aurora: f32,
    pub fog: f32,
    pub fog_height: f32,
    /// Eigene Farbe des Nebels, und wie sehr sie gilt: 0 = er nimmt die des Himmels an
    pub fog_color: [f32; 3],
    pub fog_own: f32,
    /// 0 = der Himmel bleibt frei von Nebel, etwa weil ein Himmelsbild seinen Dunst schon zeigt
    pub fog_sky: f32,
    /// Ab dieser Entfernung in Metern zeigt der Nebel den Himmel dahinter, 0 = nie
    pub fog_fade: f32,
    /// So viel Sonne streut der Nebel auch zur Seite und zurück. 0 = er leuchtet nur zur Sonne hin
    pub fog_back: f32,
    /// So weit reicht der Volumennebel mit Lichtstrahlen, in Metern
    pub fog_far: f32,
    /// Staub, der im Licht tanzt. 0 = saubere Luft, 1 = viel
    pub dust: f32,
    pub snowfall: f32,
    pub wind: f32,
    pub exposure: f32,
    pub saturation: f32,
    /// Härte der Tonkurve, 1 = neutral
    pub contrast: f32,
    pub lift: [f32; 3],
    pub vignette: f32,
    /// Automatischer Schnee auf allen Objekten
    pub snow_cover: f32,
    /// Boden und Dinge verwachsen miteinander. Ohne diese Tabelle kostet es nichts
    pub contact: Option<ContactDesc>,
    pub meter: Meter,
    pub regions: Regions,
    pub grade: Grade,
    pub glare: Glare,
}
impl Env {
    pub fn sun_dir(&self) -> glam::Vec3 {
        let (a, h) = (self.sun_angle.to_radians(), self.sun_height.to_radians());
        glam::Vec3::new(a.cos() * h.cos(), h.sin(), a.sin() * h.cos())
    }
}
impl Default for Env {
    fn default() -> Self {
        Self {
            sun_angle: 215.0,
            sun_height: 24.0,
            sun_color: [0.62, 0.76, 1.0],
            sun_strength: 1.5,
            sun_size: 1.2,
            moon: true,
            sun_disc: 1.0,
            sky_image: String::new(),
            sky_turn: 0.0,
            zenith: [0.030, 0.060, 0.135],
            horizon: [0.16, 0.24, 0.36],
            sky: 1.0,
            sky_look: 1.0,
            indoor: 0.0,
            clouds: 0.45,
            aurora: 1.0,
            fog: 0.010,
            fog_height: 5.0,
            fog_color: [0.16, 0.24, 0.36],
            fog_own: 0.0,
            fog_sky: 1.0,
            fog_fade: 0.0,
            fog_back: 1.0,
            fog_far: 70.0,
            dust: 0.0,
            snowfall: 0.5,
            wind: 1.0,
            exposure: 1.6,
            saturation: 1.05,
            contrast: 1.0,
            lift: [0.004, 0.006, 0.012],
            vignette: 0.55,
            snow_cover: 0.6,
            contact: None,
            meter: Meter::default(),
            regions: Regions::default(),
            grade: Grade::default(),
            glare: Glare::default(),
        }
    }
}
