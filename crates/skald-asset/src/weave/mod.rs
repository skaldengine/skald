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

pub const WEAVE_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FabricDesc {
    pub materials: Vec<String>,
    pub spacing: f32,
    pub weight: f32,
    pub stiff: f32,
    pub stretch: f32,
    pub sail: f32,
    pub damping: f32,
    pub tear: f32,
    pub thick: f32,
    pub grip: f32,
    pub pins: Vec<String>,
    pub hem: f32,
    pub solid: bool,
    pub density: f32,
    pub firm: f32,
    pub dent: f32,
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

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default, PartialEq)]
pub struct Knot {
    pub pos: [f32; 3],
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default, PartialEq)]
pub struct Thread {
    pub vertex: u32,
    pub knots: [u16; 4],
    pub weights: [u8; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Weave {
    pub desc: FabricDesc,
    pub knots: Vec<Knot>,
    pub tris: Vec<[u32; 3]>,
    pub threads: Vec<Thread>,
}
#[derive(Serialize, Deserialize)]
struct Head {
    desc: FabricDesc,
    lens: [usize; 3],
}

impl Weave {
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
    pub fn soften(&mut self, d: &FabricDesc) {
        self.cloth = if d.materials.is_empty() { self.materials.clone() } else { d.materials.clone() };
        if self.bones.is_empty() {
            let (pos, rot) = Default::default();
            self.bones = vec![crate::Bone { name: "cloth".into(), parent: -1, pos, rot }];
            self.skin = vec![crate::Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; self.vertices.len()];
        }
    }
}
