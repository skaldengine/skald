//! Stoff: aus den Dreiecken eines Modells ein gröberes, gleichmäßiges Netz zum Rechnen und dazu, welche Ecke des
//! Modells an welchen seiner Punkte hängt.
mod bind;
mod knots;
#[cfg(test)]
mod tests;

use crate::{
    Model, RawMesh,
    packed::{open, save},
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path};

/// Erhöhen, wenn dieselbe Beschreibung ein anderes Netz ergibt
pub const WEAVE_VERSION: u32 = 1;

/// Ein Eintrag in `fabrics.toml`
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FabricDesc {
    /// Nur diese Materialien sind Stoff, leer = das ganze Modell
    pub materials: Vec<String>,
    /// Abstand der Rechenpunkte in m
    pub spacing: f32,
    /// kg/m²
    pub weight: f32,
    /// 0 = fällt wie Seide, 1 = steif wie Leder
    pub stiff: f32,
    /// Wie sehr er sich dehnt: 0 = gar nicht, 0.1 = gut 10 % unter seinem eigenen Gewicht
    pub stretch: f32,
    /// Wie viel Wind er fängt, 1 = dicht gewebt
    pub sail: f32,
    /// Bremst das Schwingen, 1/s
    pub damping: f32,
    /// Reißt bei dieser Dehnung (0.3 = 30 %), 0 = nie
    pub tear: f32,
    /// Abstand zu Körpern in m
    pub thick: f32,
    /// Reibung an Körpern
    pub grip: f32,
    /// Figuren: Punkte, die überwiegend an diesen Knochen hängen, bleiben daran. Leer = der obere Rand
    pub pins: Vec<String>,
    /// So breit ist der festgenähte obere Rand in m
    pub hem: f32,
    /// Durch und durch weich statt nur eine Haut: Kissen, Reifen, Gallert
    pub solid: bool,
    /// Nur `solid`: kg/m³
    pub density: f32,
    /// Nur `solid`: Festigkeit in kPa. 5 = Gallert, 20 = Kissen, 300 = Autoreifen
    pub firm: f32,
    /// Nur `solid`: Ab dieser Verformung bleibt eine Beule (0.02 = 2 %), 0 = springt immer zurück
    pub dent: f32,
    /// Stoff für Klang und Staub, siehe `impacts.toml`
    pub material: String,
}
impl Default for FabricDesc {
    fn default() -> Self {
        Self {
            materials: vec![],
            spacing: 0.06,
            weight: 0.35,
            stiff: 0.15,
            stretch: 0.0,
            sail: 1.0,
            damping: 0.6,
            tear: 0.0,
            thick: 0.012,
            grip: 0.5,
            pins: vec![],
            hem: 0.05,
            solid: false,
            density: 80.0,
            firm: 20.0,
            dent: 0.0,
            material: String::new(),
        }
    }
}
impl FabricDesc {
    pub fn check(&self, name: &str) -> Result<()> {
        ensure!(self.spacing >= 0.01, "{name}: spacing must be at least 0.01 m");
        ensure!(self.weight > 0.0, "{name}: weight must be above 0");
        ensure!((0.0..=1.0).contains(&self.stiff), "{name}: stiff goes from 0 to 1");
        ensure!(self.density > 0.0 && self.firm > 0.0, "{name}: density and firm must be above 0");
        ensure!(self.dent >= 0.0, "{name}: dent must not be negative");
        ensure!(!self.solid || self.tear == 0.0, "{name}: solid things cannot tear, leave out 'tear'");
        ensure!(self.tear == 0.0 || self.tear >= 0.05, "{name}: tear must be 0 or at least 0.05");
        Ok(())
    }
}

/// Punkt des Rechennetzes
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default, PartialEq)]
pub struct Knot {
    pub pos: [f32; 3],
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}
/// Eine Ecke des Modells und die drei Punkte, an denen sie hängt
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default, PartialEq)]
pub struct Thread {
    pub vertex: u32,
    /// Drei Punkte, danach die Nummer ihres Dreiecks
    pub knots: [u16; 4],
    pub weights: [u8; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Weave {
    pub desc: FabricDesc,
    pub knots: Vec<Knot>,
    pub tris: Vec<[u32; 3]>,
    /// Aufsteigend nach Ecke
    pub threads: Vec<Thread>,
}
#[derive(Serialize, Deserialize)]
struct Head {
    desc: FabricDesc,
    lens: [usize; 3],
}

impl Weave {
    /// `raw` gibt das Netz zum Rechnen, `m` die Ecken, die gezeichnet werden
    pub fn new(raw: &RawMesh, m: &Model, d: &FabricDesc) -> Result<Self> {
        for n in &d.materials {
            ensure!(raw.materials.contains(n), "there is no material '{n}'. Available: {:?}", raw.materials);
        }
        let of = |list: &[String], k: u32| d.materials.is_empty() || d.materials.contains(&list[k as usize]);
        let found = knots::knots(raw, |k| of(&raw.materials, k), d.spacing);
        let (knots, tris) = found.with_context(|| {
            let s = d.spacing;
            format!("the cloth is far too large for a spacing of {s} m, raise 'spacing' or check the size of the model")
        })?;
        ensure!(tris.len() > 1, "the cloth is smaller than its spacing of {} m", d.spacing);
        ensure!(knots.len() < 12_000, "the cloth would have {} points, raise 'spacing'", knots.len());
        let threads = bind::threads(&m.figure, |k| of(&m.info.materials, k), &knots, &tris);
        Ok(Self { desc: d.clone(), knots, tris, threads })
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let parts: [&[u8]; 3] =
            [bytemuck::cast_slice(&self.knots), bytemuck::cast_slice(&self.tris), bytemuck::cast_slice(&self.threads)];
        save(path, 3, &Head { desc: self.desc.clone(), lens: parts.map(|p| p.len()) }, &parts)
    }
    pub fn load(path: &Path) -> Result<Self> {
        let (mut z, head) = open(path)?;
        let h: Head = serde_json::from_slice(&head)?;
        let mut field = |n: usize| -> Result<Vec<u8>> {
            let mut b = vec![0; n];
            z.read_exact(&mut b)?;
            Ok(b)
        };
        let [a, b, c] = h.lens;
        let (a, b, c) = (field(a)?, field(b)?, field(c)?);
        Ok(Self {
            desc: h.desc,
            knots: bytemuck::pod_collect_to_vec(&a),
            tris: bytemuck::pod_collect_to_vec(&b),
            threads: bytemuck::pod_collect_to_vec(&c),
        })
    }
    pub fn at(&self, k: usize) -> Vec3 {
        self.knots[k].pos.into()
    }
}
impl RawMesh {
    /// Als Stoff aufbereiten. Ein starres Modell bekommt einen Knochen, damit seine Ecken in jedem Bild woanders
    /// liegen dürfen
    pub fn soften(&mut self, d: &FabricDesc) {
        self.cloth = if d.materials.is_empty() { self.materials.clone() } else { d.materials.clone() };
        if self.bones.is_empty() {
            let (pos, rot) = Default::default();
            self.bones = vec![crate::Bone { name: "cloth".into(), parent: -1, pos, rot }];
            self.skin = vec![crate::Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; self.vertices.len()];
        }
    }
}
