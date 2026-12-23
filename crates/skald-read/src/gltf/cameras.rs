//! Kameras der Szene.
use super::{Doc, Node, float, index};
use glam::Vec3;

/// Eine Kamera an ihrem Platz, in der Lage der Datei
#[derive(Clone, Debug)]
pub struct Camera {
    pub name: String,
    /// Stelle in den Knoten der Szene
    pub node: usize,
    pub pos: Vec3,
    /// Wohin sie schaut
    pub dir: Vec3,
    /// Senkrechter Blickwinkel in Grad
    pub fov: f32,
}
impl Doc {
    /// Nur solche mit Perspektive
    pub fn cameras(&self, nodes: &[Node]) -> Vec<Camera> {
        let camera = |(k, n): (usize, &Node)| {
            let c = self.list("cameras").get(index(&self.list("nodes")[n.index]["camera"])?)?;
            let own = [Some(n.name.as_str()), c["name"].as_str()].into_iter().flatten().find(|n| !n.is_empty());
            Some(Camera {
                name: own.unwrap_or("camera").into(),
                node: k,
                pos: n.global.w_axis.truncate(),
                dir: n.global.transform_vector3(Vec3::NEG_Z).try_normalize()?,
                fov: float(&c.get("perspective")?["yfov"], 0.8).to_degrees().clamp(1.0, 170.0),
            })
        };
        nodes.iter().enumerate().filter_map(camera).filter(|c| c.pos.is_finite()).collect()
    }
}
