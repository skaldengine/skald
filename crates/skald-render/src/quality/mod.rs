//! Was ein Bild kosten darf. [`Quality`] sind die Regler für Zeit auf der Karte, [`Look`] ist Geschmack und kostet
//! fast nichts. Die Vorgaben von [`Quality::default`] entsprechen der Stufe `high`.
mod look;
mod preset;
mod upscaler;

pub use look::{Hdr, Look, Vision};
pub use preset::PRESETS;
pub(crate) use upscaler::MODES;
pub use upscaler::{Upscaler, Upscaling};

use serde::{Deserialize, Serialize};

/// Wie viele Bildpunkte je Bild einen eigenen Strahl bekommen. Die übrigen fragen ihre Nachbarn, und welche das
/// sind, wechselt mit jedem Bild.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rays {
    Off,
    Quarter,
    Half,
    #[default]
    Full,
}
impl Rays {
    /// Ein Strahl je so viele Punkte, 0 = keiner
    pub fn stride(self) -> u32 {
        [0, 4, 2, 1][self as usize]
    }
}

/// Stufe für Teile, deren Einzelwerte niemanden interessieren
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Off,
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}
impl Level {
    /// Wert zu dieser Stufe, von `off` bis `ultra`
    pub fn of<T: Copy>(self, all: [T; 5]) -> T {
        all[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Quality {
    /// Renderauflösung im Verhältnis zur Ausgabe
    pub scale: f32,
    /// false: vorberechnetes Umgebungslicht statt Raytracing für Indirektes und Spiegelungen
    pub gi: bool,
    /// Erlaubter Geometriefehler in Pixeln
    pub lod: f32,
    /// So lange dauert der Wechsel von einer Detailstufe zur nächsten (s), 0 = auf einmal
    pub fade: f32,
    pub sharpen: f32,
    /// Strahlen zu Sonne und Lampen
    pub shadows: Rays,
    /// Indirektes Licht: Strahlen und wie weit sie reichen (m)
    pub indirect: Rays,
    pub indirect_reach: f32,
    /// Spiegelungen: Strahlen, Reichweite (m) und bis zu welcher Rauheit
    pub reflections: Rays,
    pub reflection_reach: f32,
    pub reflection_rough: f32,
    /// Strahlen je Bildpunkt und Bild für beides, 1 bis 4
    pub samples: u32,
    /// Abpraller, die außerhalb des Bildes weiterverfolgt werden. Im Bild wandert Licht ohnehin weiter
    pub bounces: u32,
    /// Licht außerhalb des Bildes merken statt raten: Höhlen bleiben dunkel, und nichts ändert sich beim Umsehen
    pub cache: bool,
    /// Schatten an den Treffern von Indirektem und Spiegelungen
    pub hit_shadows: bool,
    /// Runden beim Glätten, 2 bis 4
    pub denoise: u32,
    pub fog: Level,
    pub water: Level,
    /// Feuer und Rauch in der Nähe strömen auf der Karte. Aus: überall Teilchen
    pub smoke: Level,
    /// Haare aus Materialien mit `groom`: wie viele ein Bild höchstens zeichnet, siehe `frame/hair/plan.rs`
    pub hair: Level,
    /// Feinheit von Wolken und Niederschlag, 0.4 bis 2
    pub weather: f32,
    /// Anteil der Schneeflocken, der Gischt und der Partikel aus Skripten
    pub particles: f32,
    /// Anteil der Pflanzen und kleinen Dinge aus `[[scatter]]` ohne festen Körper
    pub plants: f32,
    /// So viele Millisekunden darf kosten, was in Massen steht. Dauert es länger, werden Bäume früher zu Bildern, dann
    /// stehen weniger Pflanzen. 0 = keine Grenze
    pub masses_ms: f32,
    /// Ferne Leute und Schwärme rechnet die Karte. Aus: Jeder ist ein Ding für sich, wie in der Nähe
    pub crowd: bool,
    /// Schärfe der Texturen: 1 = ein Texturpunkt je Bildpunkt
    pub textures: f32,
    /// Höchster Anteil des Grafikspeichers
    pub memory: f32,
    /// Proben für Tiefenschärfe und Bewegungsunschärfe
    pub effects: Level,
    /// Statt zu entrauschen alle Bilder mitteln, seit die Kamera steht: das Vorbild für Vergleiche
    pub reference: bool,
}
impl Default for Quality {
    fn default() -> Self {
        Self {
            scale: 0.67,
            gi: true,
            lod: 2.2,
            fade: 0.15,
            sharpen: 0.55,
            shadows: Rays::Full,
            indirect: Rays::Full,
            indirect_reach: 60.0,
            reflections: Rays::Full,
            reflection_reach: 80.0,
            reflection_rough: 0.62,
            samples: 1,
            bounces: 1,
            cache: false,
            hit_shadows: true,
            denoise: 4,
            fog: Level::High,
            water: Level::High,
            smoke: Level::High,
            hair: Level::High,
            weather: 1.0,
            particles: 1.0,
            plants: 1.0,
            masses_ms: 8.0,
            crowd: false,
            textures: 1.0,
            memory: 0.84,
            effects: Level::High,
            reference: false,
        }
    }
}
impl Quality {
    /// Weicht das Licht vom vollen Weg ab? Der volle Weg bleibt der kürzeste Shader.
    pub(crate) fn sparse(&self) -> bool {
        let full = Self::default();
        (self.shadows, self.samples, self.bounces, self.hit_shadows)
            != (full.shadows, full.samples, full.bounces, full.hit_shadows)
            || self.gi && (self.indirect, self.reflections) != (full.indirect, full.reflections)
            || (self.indirect_reach, self.reflection_reach, self.reflection_rough)
                != (full.indirect_reach, full.reflection_reach, full.reflection_rough)
    }
}
