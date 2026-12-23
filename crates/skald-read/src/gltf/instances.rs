//! Abzüge eines Knotens (EXT_mesh_gpu_instancing): dasselbe Netz an vielen Stellen.
use super::{Doc, index};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

impl Doc {
    /// Lagen der Abzüge, vom Knoten aus gesehen. `None`: das Netz steht einmal da, am Knoten selbst
    pub fn instances(&self, node: usize) -> Result<Option<Vec<Mat4>>> {
        let a = &self.at("nodes", node)?["extensions"]["EXT_mesh_gpu_instancing"]["attributes"];
        let moved = self.instance_field::<3>(a, "TRANSLATION")?;
        let turned = self.instance_field::<4>(a, "ROTATION")?;
        let sized = self.instance_field::<3>(a, "SCALE")?;
        let counts = [moved.as_ref().map(Vec::len), turned.as_ref().map(Vec::len), sized.as_ref().map(Vec::len)];
        let Some(n) = counts.into_iter().flatten().next() else { return Ok(None) };
        ensure!(counts.into_iter().flatten().all(|c| c == n), "the instances of node {node} have different counts");
        let one = |i: usize| {
            let r = turned.as_ref().map_or(Quat::IDENTITY, |v| Quat::from_array(v[i]));
            Mat4::from_scale_rotation_translation(
                sized.as_ref().map_or(Vec3::ONE, |v| v[i].into()),
                if r.length() > 1e-6 { r.normalize() } else { Quat::IDENTITY },
                moved.as_ref().map_or(Vec3::ZERO, |v| v[i].into()),
            )
        };
        Ok(Some((0..n).map(one).collect()))
    }
    fn instance_field<const N: usize>(&self, a: &Value, k: &str) -> Result<Option<Vec<[f32; N]>>> {
        index(&a[k]).map(|i| self.vecs::<N>(i)).transpose()
    }
}
