//! Womit jeder Schritt eines Bildes arbeitet.
use super::{Last, Targets, eye::Eye};
use crate::View;
use skald_gpu::Pipelines;

/// Was jeder Schritt sehen darf
pub struct Ctx<'a> {
    pub(super) v: &'a View,
    pub(super) t: &'a Targets,
    pub(super) pl: &'a Pipelines,
    /// Adresse der Rahmendaten, siehe `data.rs`
    pub(super) f: u64,
    /// Welche Hälfte der Bilderpaare zu diesem und welche zum letzten Bild gehört
    pub(super) cur: usize,
    pub(super) old: usize,
    pub(super) eye: &'a Eye,
    pub(super) last: &'a Last,
    /// 1: Dieses Bild schließt an keines an, 2: nur die Verläufe in Renderauflösung beginnen neu
    pub(super) reset: u32,
    /// Adresse der gemessenen Belichtung
    pub(super) expo: u64,
    /// Anteil von allem, was in Massen fliegt
    pub(super) crowd: f32,
    /// Bild mit dem Licht in der Haut, siehe `skin.rs`
    pub(super) skin: u32,
    /// Was gerade ausgeschaltet ist, siehe `trial.rs`
    pub(super) tests: u64,
    /// Erste Zeile der Shader des Spiels an Teilchen, Bändern, in Rechenschritten, über dem Bild, auf Wasser und
    /// in der Oberfläche
    pub(super) looks: [u32; 6],
}
