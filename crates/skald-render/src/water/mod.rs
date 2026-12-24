//! Wasser: Beschreibung in der Szene. Lauf der Flüsse, Karte des Wasserstands und Wellen liegen daneben.
mod course;
mod level;
mod live;
mod sea;
mod shore;
mod sim;
mod spectrum;
mod swell;

pub use course::{COLS, Fall};
pub use level::{DRY, WaterSet};
pub use live::{Cell, Cells, Hull, Live, Tide};
pub use sea::{Bin, SEA_EDGE, SEA_SIZE, Sea, SeaDesc, SeaKept, SeaView, Shelf, Start, Trail, ground as sea_ground};
pub use shore::Shore;
pub use sim::{Edge, SimDesc, SpringDesc};
pub use spectrum::{PATCH, WAVE_N, spectrum};
pub use swell::{Swell, SwellDesc, TRAINS, Train};

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Ein Gewässer: Fluss mit `path` oder See mit `size`. Das Ufer entsteht von selbst, wo der Boden durch den Spiegel
/// stößt.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WaterDesc {
    pub name: String,
    /// Fluss: Punkte [x, y, z, breite] auf der Oberfläche, in Fließrichtung. Steile Strecken werden zum Wasserfall
    pub path: Vec<[f32; 4]>,
    /// See: Mitte des Spiegels
    pub pos: Vec3,
    /// See: Kanten in x und z
    pub size: [f32; 2],
    /// Fließgeschwindigkeit in m/s, in steilen Strecken von selbst schneller
    pub flow: f32,
    /// Wellen: 0 = Spiegel, 0.4 = Teich, 1 = Wind auf dem See, 2 = Sturm
    pub waves: f32,
    /// Sichttiefe in Metern
    pub clear: f32,
    /// Farbe des tiefen Wassers
    pub color: [f32; 3],
    pub foam: f32,
    /// Shader des Spiels mit einer Funktion `water`, und seine Werte
    pub shader: String,
    pub values: crate::Shade,
    /// Regen: 0 = keiner, 1 = Wolkenbruch
    pub rain: f32,
    /// Fluss: Kubikmeter je Sekunde, die er an seinem Anfang aus gerechnetem Wasser holt und am Ende hineingießt
    pub volume: f32,
    /// See: Stand wird gerechnet
    pub sim: Option<SimDesc>,
    /// Lange Wellen
    pub swell: Option<SwellDesc>,
    /// Offenes Meer: Der Wind macht die Wellen
    pub sea: Option<SeaDesc>,
    /// Zuläufe und Abflüsse
    pub springs: Vec<SpringDesc>,
    /// Punkte auf der Oberfläche von Räumen, die am Anfang anders hoch gefüllt sind als `pos`
    pub fill: Vec<Vec3>,
    /// Nur zwischen diesen Höhen liegt dieses Wasser. Für Gewässer übereinander und unter Dächern
    pub top: Option<f32>,
    pub bottom: Option<f32>,
    /// See einer Landschaft: Nur innerhalb dieses Ufers steht Wasser
    #[serde(skip)]
    pub shore: Option<Arc<Shore>>,
    /// Stück eines längeren Flusses: So weit ist das Muster an seinem Anfang schon gewandert
    #[serde(skip)]
    pub begin: f32,
    /// Teil einer Landschaft: Es rückt mit der Kamera nach und bleibt dabei dasselbe Gewässer
    #[serde(skip)]
    pub land: bool,
}
impl Default for WaterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            path: vec![],
            pos: Vec3::ZERO,
            size: [0.0; 2],
            flow: 1.0,
            waves: 0.4,
            clear: 4.0,
            color: [0.035, 0.12, 0.10],
            foam: 1.0,
            shader: String::new(),
            values: crate::Shade::new(),
            rain: 0.0,
            volume: 0.0,
            sim: None,
            swell: None,
            sea: None,
            springs: vec![],
            fill: vec![],
            top: None,
            bottom: None,
            shore: None,
            begin: 0.0,
            land: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WaterGpu {
    pub verts: u64,
    pub cols: u32,
    pub rows: u32,
    pub pos: [f32; 3],
    pub waves: f32,
    pub size: [f32; 2],
    pub clear: f32,
    pub foam: f32,
    pub color: [f32; 3],
    pub murk: f32,
    pub absorb: [f32; 3],
    pub speed: f32,
    pub rain: f32,
    /// 1: Nur wo die Karte des Wasserstands diesen See zeigt
    pub bound: f32,
}
/// Raster des Sees unter der Kamera
pub const GRID: u32 = 200;

impl WaterDesc {
    pub fn gpu(&self, verts: u64, count: usize) -> WaterGpu {
        // Rot verschwindet zuerst, Blaugrün reicht am weitesten
        let k = 1.6 / self.clear.max(0.05);
        let river = verts != 0;
        WaterGpu {
            verts,
            cols: if river { COLS as u32 } else { GRID },
            rows: if river { (count / COLS) as u32 } else { GRID },
            pos: self.pos.into(),
            waves: self.waves,
            size: self.size,
            clear: self.clear,
            foam: self.foam,
            color: self.color,
            murk: 0.9 / self.clear.max(0.05),
            absorb: [k * 1.0, k * 0.34, k * 0.38],
            speed: self.flow,
            rain: self.rain,
            bound: self.shore.is_some() as u8 as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rivers_fall_and_have_a_level() {
        let w = WaterDesc {
            path: vec![[0.0, 8.0, -20.0, 4.0], [0.0, 8.0, -10.0, 4.0], [0.0, 0.0, -9.0, 4.0], [0.0, 0.0, 10.0, 6.0]],
            flow: 2.0,
            ..Default::default()
        };
        let b = w.band();
        assert_eq!(b.len() % COLS, 0);
        assert!(b.iter().any(|v| v.steep > 0.9) && b.windows(COLS + 1).all(|v| v[COLS].pos[1] <= v[0].pos[1] + 1e-4));
        let s =
            WaterSet::new(&[w, WaterDesc { pos: Vec3::new(30.0, 2.0, 0.0), size: [10.0, 10.0], ..Default::default() }]);
        assert!((s.at(0.0, -15.0).unwrap().y - 8.0).abs() < 0.05);
        let v = s.at(1.0, 5.0).unwrap();
        assert!(v.y.abs() < 0.05 && v.z > 1.5);
        assert_eq!(s.at(30.0, 3.0).unwrap().y, 2.0);
        assert!(s.at(18.0, 0.0).is_none());
    }
}
