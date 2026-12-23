//! Welche Verfahren und Stufen es gibt, zum Auswählen in Einstellungen.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    #[default]
    Skald,
    Fsr,
    Xess,
    Dlss,
}
impl Method {
    pub const ALL: [Method; 4] = [Method::Skald, Method::Fsr, Method::Xess, Method::Dlss];
    pub fn id(self) -> &'static str {
        ["skald", "fsr", "xess", "dlss"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Skald", "AMD FSR 3.1", "Intel XeSS", "NVIDIA DLSS"][self as usize]
    }
}

/// Eine Stufe: Name und Renderauflösung im Verhältnis zur Ausgabe
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Mode {
    pub id: &'static str,
    pub name: &'static str,
    pub scale: f32,
}
const fn mode(id: &'static str, name: &'static str, scale: f32) -> Mode {
    Mode { id, name, scale }
}
/// Alle Verfahren kennen dieselben Stufen, damit ein Wechsel des Verfahrens die Schärfe der Eingabe nicht ändert
pub const MODES: [Mode; 5] = [
    mode("native", "Native", 1.0),
    mode("quality", "Quality", 0.667),
    mode("balanced", "Balanced", 0.588),
    mode("performance", "Performance", 0.5),
    mode("fastest", "Fastest", 0.334),
];

/// Was ein Menü über ein Verfahren wissen muss
#[derive(Clone, Debug, Serialize)]
pub struct UpscalerInfo {
    /// Wert für `quality.upscaler`
    pub id: &'static str,
    pub name: &'static str,
    pub modes: Vec<Mode>,
    /// So viele errechnete Bilder je gezeichnetem kann es dazugeben. Leer: Diese Karte kann sie nicht zeigen
    pub frames: Vec<u32>,
    pub available: bool,
    /// Version, oder warum es hier nicht geht
    pub note: String,
}

impl crate::Renderer {
    /// Alle Verfahren, auch die, die auf diesem Rechner fehlen
    pub fn upscalers(&self) -> Vec<UpscalerInfo> {
        let info = |m: Method| {
            let (available, note) = self.passes.upscale.status(m);
            let frames = self.gpu.side.map(|_| 1).into_iter().collect();
            UpscalerInfo { id: m.id(), name: m.name(), modes: MODES.to_vec(), frames, available, note }
        };
        Method::ALL.map(info).into()
    }
}
