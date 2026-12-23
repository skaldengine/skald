//! Lampen der Szene (KHR_lights_punctual).
use super::{Doc, Node, float, floats, index};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Point,
    /// Voll bis zum ersten Winkel, nichts ab dem zweiten, in Grad von der Mitte aus
    Spot([f32; 2]),
    /// Sonne
    Far,
}
/// Eine Lampe an ihrem Platz in der Szene, in der Lage der Datei
#[derive(Clone, Debug)]
pub struct Lamp {
    pub name: String,
    /// Stelle in den Knoten der Szene
    pub node: usize,
    pub shape: Shape,
    pub pos: Vec3,
    /// Wohin sie scheint
    pub dir: Vec3,
    /// Lineare Farbe
    pub color: Vec3,
    /// Candela, bei der Sonne Lux
    pub power: f32,
    /// So weit reicht sie, in Metern. Ohne Angabe unbegrenzt
    pub range: Option<f32>,
}
impl Doc {
    pub fn lamps(&self, nodes: &[Node]) -> Vec<Lamp> {
        let all = self.j["extensions"]["KHR_lights_punctual"]["lights"].as_array().map_or(&[][..], |a| a);
        let lamp = |(k, n): (usize, &Node)| {
            let l = all.get(index(&self.list("nodes")[n.index]["extensions"]["KHR_lights_punctual"]["light"])?)?;
            let cone = |k: &str, or: f32| float(&l["spot"][k], or).clamp(0.0, 1.56).to_degrees();
            let own = [l["name"].as_str(), Some(n.name.as_str())].into_iter().flatten().find(|n| !n.is_empty());
            Some(Lamp {
                name: own.unwrap_or("lamp").into(),
                node: k,
                shape: match l["type"].as_str()? {
                    "point" => Shape::Point,
                    "spot" => Shape::Spot([cone("innerConeAngle", 0.0), cone("outerConeAngle", 0.785_398)]),
                    "directional" => Shape::Far,
                    _ => return None,
                },
                pos: n.global.w_axis.truncate(),
                dir: n.global.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Y),
                color: floats::<3>(&l["color"], [1.0; 3]).into(),
                power: float(&l["intensity"], 1.0).max(0.0),
                range: Some(float(&l["range"], 0.0)).filter(|r| *r > 0.0),
            })
        };
        nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| !n.hidden)
            .filter_map(lamp)
            .filter(|l| l.pos.is_finite() && l.power.is_finite())
            .collect()
    }
}
