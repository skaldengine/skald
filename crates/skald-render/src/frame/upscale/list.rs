//! Welche Verfahren es gibt und wie sie in der Liste für das Menü stehen.
use super::Upscale;
use crate::quality::{MODES, Upscaler};
use skald_gpu::Gpu;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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
    /// Verfahren zum Namen in den Einstellungen. Unbekanntes wird das eigene
    pub fn of(id: &str) -> Self {
        Self::ALL.into_iter().find(|m| m.id() == id).unwrap_or_default()
    }
}
impl Upscale {
    /// Alle Verfahren, auch die, die auf diesem Rechner fehlen
    pub fn list(&self, gpu: &Gpu) -> Vec<Upscaler> {
        let one = |m: Method| {
            let (works, note) = self.status(m);
            Upscaler {
                id: m.id().into(),
                label: m.name().into(),
                modes: MODES.map(|(n, s)| (n.into(), s)).into(),
                // Zwischenbilder rechnet die Engine selbst, sie gehen mit jedem Verfahren
                frames: if gpu.shows_beside() { vec![1] } else { vec![] },
                missing: (!works).then(|| note.clone()),
                note,
            }
        };
        Method::ALL.map(one).into()
    }
}
