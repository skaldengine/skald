//! Formen der Festkörper: aus dem Schlüssel `collider` einer Szene oder aus den Dreiecken eines Modells.
use super::{Phys, v};
use crate::scene::ColliderDesc;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use rapier3d::prelude::*;

pub(super) fn builder(d: &ColliderDesc, scale: Vec3, mesh: Option<&TriMesh>) -> Result<Option<ColliderBuilder>> {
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
            ColliderBuilder::new(SharedShape::new(m.clone().scaled(v(scale))))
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
        let i = (0..t.len() as u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect();
        self.meshes.insert(
            name.into(),
            TriMesh::new(t.iter().flatten().map(|p| v(*p)).collect(), i)
                .map_err(|e| anyhow::anyhow!("model '{name}' cannot be a collider: {e}"))?,
        );
        Ok(())
    }
}
