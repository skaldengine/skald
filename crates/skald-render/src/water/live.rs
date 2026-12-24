//! Was das Spiel dem Renderer in jedem Bild über bewegtes Wasser sagt: Stände, Züge der Dünung, gerechnete Zellen und
//! die Rümpfe, in denen kein Wasser steht. Gegenstück: shaders/water_live.slang
use super::{SeaView, Train};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use half::f16;
use std::sync::Arc;

/// Eine Zelle eines gerechneten Beckens
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Cell {
    /// Höhe des Spiegels, in trockenen Zellen die des Grundes
    pub level: f32,
    /// Strömung in x und z
    pub flow: [f16; 2],
    pub depth: f16,
    /// Wie sehr es hier brodelt: brechende Wellen, Schnellen, Aufprall
    pub churn: f16,
}
impl Cell {
    pub fn new(level: f32, flow: [f32; 2], depth: f32, churn: f32) -> Self {
        Self { level, flow: flow.map(f16::from_f32), depth: f16::from_f32(depth), churn: f16::from_f32(churn) }
    }
}
/// Ausschnitt eines Beckens rund um die Kamera
#[derive(Clone, Debug, Default)]
pub struct Cells {
    pub corner: [f32; 2],
    pub cell: f32,
    pub n: [u32; 2],
    /// Bleibt dieselbe, solange sich nichts bewegt
    pub list: Arc<Vec<Cell>>,
}
/// Ein Gewässer, in derselben Reihenfolge wie im `WaterSet`
#[derive(Clone, Debug, Default)]
pub struct Live {
    /// Stand gegenüber der Szene
    pub lift: f32,
    pub trains: Vec<Train>,
    pub cells: Option<Cells>,
    /// Gerechnetes Gebiet: Ecke und Kanten, und ob dahinter offenes Wasser liegt
    pub area: [f32; 4],
    pub open: bool,
    /// Nur zwischen diesen Höhen liegt es
    pub span: [f32; 2],
    /// Seine Wellen sind die aus `Tide::sea`
    pub sea: bool,
}
impl Live {
    /// Wird seine Oberfläche mit Kacheln bis zum Horizont gezeichnet?
    pub fn moves(&self) -> bool {
        self.sea || self.cells.is_some() || !self.trains.is_empty()
    }
}
/// Ein Rumpf: Innen ist es trocken
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Hull {
    pub pos: [f32; 3],
    pub long: f32,
    pub turn: [f32; 4],
    pub wide: f32,
    pub high: f32,
    pub bow: f32,
    pub pad: f32,
}
impl Hull {
    /// `size`: Länge, Breite, Höhe
    pub fn new(mid: Vec3, turn: Quat, size: [f32; 3], bow: f32) -> Self {
        let [long, wide, high] = size.map(|v| v * 0.5);
        Self { pos: mid.into(), long, turn: turn.to_array(), wide, high, bow, pad: 0.0 }
    }
}
/// Alles bewegte Wasser eines Bildes
#[derive(Clone, Debug, Default)]
pub struct Tide {
    pub list: Vec<Live>,
    pub hulls: Vec<Hull>,
    /// Gewässer über der Kamera und sein Stand dort
    pub eye: Option<(usize, f32)>,
    /// Seegang des offenen Meeres. Eine Szene hat höchstens einen
    pub sea: Option<SeaView>,
}
impl Tide {
    /// Stand des gerechneten Wassers an einer Stelle, das `y` am nächsten kommt
    pub fn level(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let all = self.list.iter().filter_map(|l| l.cells.as_ref()?.level(x, z));
        all.min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
    }
}
impl Cells {
    fn level(&self, x: f32, z: f32) -> Option<f32> {
        let (u, v) = ((x - self.corner[0]) / self.cell, (z - self.corner[1]) / self.cell);
        let inside = u >= 0.0 && v >= 0.0 && u < self.n[0] as f32 && v < self.n[1] as f32;
        let c = self.list.get((inside.then_some(v as usize)?) * self.n[0] as usize + u as usize)?;
        (c.depth > f16::ZERO).then_some(c.level)
    }
}
