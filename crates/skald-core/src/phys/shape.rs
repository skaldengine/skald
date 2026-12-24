//! Formen der Festkörper: aus dem Schlüssel `collider` einer Szene oder aus den Dreiecken eines Modells.
use super::{Phys, Stone, V, v};
use crate::scene::ColliderDesc;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use rapier3d::prelude::*;
use std::{collections::HashMap, sync::Arc};

pub(super) fn builder(d: &ColliderDesc, scale: Vec3, mesh: Option<&Faces>) -> Result<Option<ColliderBuilder>> {
    let (s, scale) = (&d.size, super::sane::grown(scale));
    let n = |k: usize| -> Result<()> {
        ensure!(s.len() == k, "collider '{}' needs {k} values in size, it has {}", d.shape, s.len());
        Ok(())
    };
    let r = scale.x.max(scale.z);
    let b = match d.shape.as_str() {
        "none" => return Ok(None),
        "box" => {
            n(3)?;
            ColliderBuilder::cuboid(s[0] * scale.x, s[1] * scale.y, s[2] * scale.z)
        }
        "sphere" => {
            n(1)?;
            ColliderBuilder::ball(s[0] * scale.max_element())
        }
        "capsule" => {
            n(2)?;
            ColliderBuilder::capsule_y(s[1] * scale.y, s[0] * r)
        }
        "cylinder" => {
            n(2)?;
            ColliderBuilder::cylinder(s[1] * scale.y, s[0] * r)
        }
        "mesh" => {
            n(0)?;
            let m = mesh.and_then(|m| m.tri.as_ref()).context(
                "collider shape 'mesh' only works for entities with a model that are listed in the scene file",
            )?;
            ColliderBuilder::new(Stone::shape(m, scale))
        }
        "hull" => {
            n(0)?;
            let m = mesh.filter(|m| !m.hull.is_empty()).context(
                "collider shape 'hull' needs a model that is listed in the scene file with this shape or in \
                 [physics] hulls",
            )?;
            let points: Vec<_> = m.hull.iter().map(|p| *p * v(scale)).collect();
            ColliderBuilder::convex_hull(&points).context("this model is too flat for the collider shape 'hull'")?
        }
        x => bail!("unknown collider shape '{x}'. Allowed: box, sphere, capsule, cylinder, hull, mesh, none"),
    };
    Ok(Some(b.friction(0.8)))
}

/// Was ein Modell an Kollisionsflächen hergibt
#[derive(Clone, Default)]
pub struct Faces {
    pub tri: Option<Arc<TriMesh>>,
    /// Ecken der konvexen Hülle
    hull: Vec<V>,
}
impl Faces {
    pub(super) fn tri(&self) -> Option<&TriMesh> {
        self.tri.as_deref()
    }
    /// Was hier fehlt, aus einer anderen Welt: Dort war vielleicht nur die Hülle gefragt und hier nur die Dreiecke
    pub(crate) fn fill(&mut self, other: Self) {
        self.tri = self.tri.take().or(other.tri);
        if self.hull.is_empty() {
            self.hull = other.hull;
        }
    }
}

impl Phys {
    pub fn has_mesh(&self, name: &str) -> bool {
        self.meshes.get(name).is_some_and(|m| m.tri.is_some())
    }
    pub fn add_mesh(&mut self, name: &str, t: &[[Vec3; 3]]) -> Result<()> {
        let m = solid_mesh(t).with_context(|| format!("model '{name}' cannot be a collider"))?;
        self.meshes.entry(name.into()).or_default().tri = Some(Arc::new(m));
        Ok(())
    }
    /// Konvexe Hülle eines Modells berechnen, höchstens etwa 60 Ecken
    pub fn add_hull(&mut self, name: &str, t: &[[Vec3; 3]]) -> Result<()> {
        let hull = hull_of(t.iter().flatten().copied());
        ensure!(hull.len() > 3, "model '{name}' is too flat for the collider shape 'hull'");
        self.meshes.entry(name.into()).or_default().hull = hull.into_iter().map(v).collect();
        Ok(())
    }
}
/// Äußerste Punkte in gleichmäßig verteilten Richtungen: eine Hülle, die einfach genug zum Rechnen ist
pub fn hull_of(points: impl Iterator<Item = Vec3>) -> Vec<Vec3> {
    let points: Vec<Vec3> = points.collect();
    let dirs = (0..90).map(|k| {
        // Goldener Schnitt auf der Kugel
        let y = 1.0 - (k as f32 + 0.5) / 45.0;
        let (s, c) = (k as f32 * 2.399_963).sin_cos();
        Vec3::new(c, 0.0, s) * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y
    });
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|a| [a, -a]);
    let mut out: Vec<Vec3> = vec![];
    for d in axes.chain(dirs) {
        if let Some(p) = points.iter().copied().reduce(|a, b| if b.dot(d) > a.dot(d) { b } else { a })
            && !out.iter().any(|q| q.distance_squared(p) < 1e-8)
        {
            out.push(p);
        }
    }
    out
}
/// Dreiecke mit Suchbaum. Gleiche Ecken liegen nur einmal da
pub fn solid_mesh(t: &[[Vec3; 3]]) -> Result<TriMesh> {
    let mut points = Vec::with_capacity(t.len());
    let mut known = HashMap::with_capacity(t.len());
    let mut corner = |p: Vec3| {
        *known.entry(p.to_array().map(f32::to_bits)).or_insert_with(|| {
            points.push(v(p));
            points.len() as u32 - 1
        })
    };
    let faces = t.iter().map(|t| t.map(&mut corner)).collect();
    points.shrink_to_fit();
    Ok(TriMesh::new(points, faces)?)
}
