//! Die Oberfläche eines Netzes auf der CPU, für Festkörper, Bewuchs, Lampen und Messungen: die Dreiecke seines
//! Strahlennetzes in der feinsten Stufe, die noch handlich ist.
use super::{Model, RayLevel, RayPart};
use anyhow::Result;
use glam::{Vec2, Vec3};
use rayon::prelude::*;

/// Ein Dreieck mit allem, was seine Ecken wissen
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub pos: [Vec3; 3],
    pub uv: [Vec2; 3],
    pub color: [[u8; 4]; 3],
    /// Platz in `MeshInfo::materials`
    pub material: u16,
}

impl Model {
    /// Nur die Orte, siehe [`Self::faces`]
    pub fn surface(&self) -> Result<Vec<[Vec3; 3]>> {
        Ok(self.faces()?.0.into_iter().map(|f| f.pos).collect())
    }
    /// Alle Dreiecke und wie weit sie höchstens vom gezeichneten Netz abweichen, in Metern
    pub fn faces(&self) -> Result<(Vec<Face>, f32)> {
        let f = &self.figure;
        if !f.vertices.is_empty() {
            let one = |(t, m): (&[u32], &u32)| {
                let v = [0, 1, 2].map(|k| &f.vertices[t[k] as usize]);
                Face {
                    pos: v.map(|v| v.pos.into()),
                    uv: v.map(|v| v.uv.into()),
                    color: v.map(|v| v.color),
                    material: *m as u16,
                }
            };
            return Ok((
                f.rt_indices.chunks_exact(3).zip(&f.rt_materials).take(self.near()).map(one).collect(),
                self.info.rt_error,
            ));
        }
        let Some(l) = self.handy() else { return Ok((vec![], 0.0)) };
        let parts: Vec<RayPart> =
            (l.first..l.first + l.count).into_par_iter().map(|p| self.part(p as usize)).collect::<Result<_>>()?;
        Ok((parts.iter().flat_map(|p| p.faces(&self.grid)).collect(), l.error))
    }
    /// Dreiecke einer Figur. Hinter ihrem feinen Strahlennetz kann das für die Ferne liegen
    pub(super) fn near(&self) -> usize {
        let (far, all) = (self.info.rt_far as usize, self.figure.rt_materials.len());
        if far > 0 { far.min(all) } else { all }
    }
    pub(super) fn handy(&self) -> Option<&RayLevel> {
        let (r, total) = (self.info.radius, self.info.source_tris);
        let most = if r > 150.0 {
            (total / 2).clamp(2_000, 1_600_000)
        } else if r > 9.0 {
            // Kleines Gelände bleibt ganz, sonst liegt ein Körper sichtbar über oder unter dem Boden
            (total / 2).clamp(total.clamp(2_000, 340_000), 900_000)
        } else {
            (total / 4).clamp(14_000, 160_000)
        };
        self.levels.iter().find(|l| l.tris as usize <= most).or(self.levels.last())
    }
}
impl RayPart {
    fn faces(&self, g: &super::Grid) -> Vec<Face> {
        let at = self.places(g);
        let uv = |k: usize| {
            let c = self.corners[k].uv;
            Vec2::new(self.uv[0] + c[0] as f32 * self.uv[2], self.uv[1] + c[1] as f32 * self.uv[3])
        };
        let one = |t: &crate::RayTri| {
            let v = t.v.map(usize::from);
            Face { pos: v.map(|k| at[k]), uv: v.map(uv), color: v.map(|k| self.corners[k].color), material: t.material }
        };
        self.tris.iter().map(one).collect()
    }
}
