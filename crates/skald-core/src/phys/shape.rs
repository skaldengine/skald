//! Formen der Festkörper: aus dem Schlüssel `collider` einer Szene oder aus den Dreiecken eines Modells.
use super::{Phys, Stone, v};
use crate::scene::ColliderDesc;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use rapier3d::prelude::*;
use std::{collections::HashMap, sync::Arc};

pub(super) fn builder(d: &ColliderDesc, scale: Vec3, mesh: Option<&Arc<TriMesh>>) -> Result<Option<ColliderBuilder>> {
    let s = &d.size;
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
            let m = mesh.context(
                "collider shape 'mesh' only works for entities with a model that are listed in the scene file",
            )?;
            ColliderBuilder::new(Stone::shape(m, scale))
        }
        x => bail!("unknown collider shape '{x}'. Allowed: box, sphere, capsule, cylinder, mesh, none"),
    };
    Ok(Some(b.friction(0.8)))
}

impl Phys {
    pub fn has_mesh(&self, name: &str) -> bool {
        self.meshes.contains_key(name)
    }
    pub fn add_mesh(&mut self, name: &str, t: &[[Vec3; 3]]) -> Result<()> {
        let m = solid_mesh(t).with_context(|| format!("model '{name}' cannot be a collider"))?;
        self.meshes.insert(name.into(), Arc::new(m));
        Ok(())
    }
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
