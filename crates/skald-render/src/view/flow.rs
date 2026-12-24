//! Feuer und Rauch, die in der Nähe strömen: Das Spiel sagt, wo es brennt, und hält die Kästen beisammen. Gerechnet und
//! gezeichnet wird auf der Karte, siehe `frame/flow`. Gegenstück der Speicherlayouts: shaders/flow_grid.slang
use crate::EffectGust;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// Höhe eines Kastens im Verhältnis zu seiner Breite
pub const FLOW_TALL: f32 = 1.5;
/// So viele Kästen zugleich, je Stufe von `Quality::smoke`
pub const FLOWS: [usize; 5] = [0, 1, 2, 3, 4];

/// Was darin brennt oder qualmt: ein gedrehter Kasten oder eine Kugel
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct FlowSource {
    pub pos: [f32; 3],
    /// So heiß wird es darin, 1 = helle Flamme
    pub heat: f32,
    pub half: [f32; 3],
    /// Brennbares je Sekunde
    pub fuel: f32,
    /// Dreht aus der Welt in den Kasten
    pub back: [f32; 4],
    pub vel: [f32; 3],
    /// Rauch je Sekunde
    pub soot: f32,
    /// Wellen je Meter in den Zungen
    pub grain: f32,
    /// 0 = brennt überall gleich, 1 = in einzelnen Zungen
    pub ragged: f32,
    pub seed: f32,
    pub ball: u32,
}

/// Wie es darin brennt und aussieht
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowLook {
    /// Anteil des Brennbaren, der in einer Sekunde verbrennt
    pub burn: f32,
    /// Rauch und Ausdehnung aus einem Teil davon
    pub soot: f32,
    pub swell: f32,
    /// Abkühlen je Sekunde, bei Hitze 1
    pub cool: f32,
    /// Anteil des Rauchs, der in einer Sekunde vergeht
    pub fade: f32,
    pub rise: f32,
    pub swirl: f32,
    pub color: [f32; 3],
    pub density: f32,
    pub tint: [f32; 3],
    pub heat: f32,
}
impl Default for FlowLook {
    fn default() -> Self {
        Self {
            burn: 4.0,
            soot: 0.6,
            swell: 0.0,
            cool: 4.0,
            fade: 0.12,
            rise: 1.0,
            swirl: 1.0,
            color: [0.16; 3],
            density: 1.0,
            tint: [1.0; 3],
            heat: 1.0,
        }
    }
}

/// Ein Kasten, in dem es strömt
#[derive(Clone, Debug, Default)]
pub struct FlowView {
    /// Bleibt gleich, solange es derselbe Rauch ist
    pub id: u64,
    /// Mitte seines Bodens und seine Breite. Die Höhe folgt aus [`FLOW_TALL`]
    pub foot: Vec3,
    pub wide: f32,
    /// Wie sehr er zu sehen ist: Der Rest gehört den Teilchen
    pub share: f32,
    pub wind: Vec3,
    pub look: FlowLook,
    pub sources: Vec<FlowSource>,
    /// Druckwellen, die ihn treffen. Die eigene Explosion schiebt schon mit ihrer Ausdehnung
    pub gusts: Vec<EffectGust>,
}
