use crate::forms::{self, Form};

pub struct Shape {
    pub name: &'static str,
    pub title: &'static str,
    pub model: &'static str,
    pub collider: &'static str,
    pub size: &'static [f64],
    pub offset: [f64; 3],
}
impl Shape {
    pub fn form(&self) -> &'static Form {
        forms::find(self.model)
    }
}
const fn shape(
    name: &'static str,
    title: &'static str,
    model: &'static str,
    collider: &'static str,
    size: &'static [f64],
    middle: f64,
) -> Shape {
    Shape { name, title, model, collider, size, offset: [0.0, middle, 0.0] }
}
pub const NAMES: &[&str] = &["cube", "sphere", "cylinder", "capsule", "plane", "ramp"];
pub const SHAPES: &[Shape] = &[
    shape("cube", "Cube", "block_box", "box", &[0.5, 0.5, 0.5], 0.5),
    shape("sphere", "Sphere", "block_sphere", "sphere", &[0.5], 0.5),
    shape("cylinder", "Cylinder", "block_cylinder", "cylinder", &[0.5, 0.5], 0.5),
    shape("capsule", "Capsule", "block_capsule", "capsule", &[0.5, 0.5], 1.0),
    shape("plane", "Plane", "block_plane", "box", &[5.0, 0.05, 5.0], -0.05),
    shape("ramp", "Ramp", "block_ramp", "hull", &[], 0.0),
];
pub fn find(name: &str) -> Option<&'static Shape> {
    SHAPES.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn ends(s: &Shape) -> (Vec3, Vec3) {
        let all = forms::body(s.form()).vertices.into_iter().map(|x| Vec3::from(x.pos));
        all.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(p), b.max(p)))
    }
    #[test]
    fn every_shape_has_its_own_model() {
        assert_eq!(SHAPES.iter().map(|s| s.name).collect::<Vec<_>>(), NAMES);
        for s in SHAPES {
            assert_eq!(s.form().model, s.model);
        }
    }
    #[test]
    fn what_is_seen_is_what_is_bumped_into() {
        for s in SHAPES.iter().filter(|s| s.collider != "hull") {
            let n = |k: usize| s.size[k] as f32;
            let half = match s.collider {
                "box" => Vec3::new(n(0), n(1), n(2)),
                "sphere" => Vec3::splat(n(0)),
                "cylinder" => Vec3::new(n(0), n(1), n(0)),
                "capsule" => Vec3::new(n(0), n(1) + n(0), n(0)),
                other => panic!("{other}"),
            };
            let (low, high) = ends(s);
            let middle = Vec3::from(s.offset.map(|v| v as f32));
            assert!(low.distance(middle - half) < 0.001, "{} {low}", s.name);
            assert!(high.distance(middle + half) < 0.001, "{} {high}", s.name);
        }
    }
    #[test]
    fn round_shapes_are_closed_and_smooth() {
        for s in ["sphere", "capsule"].map(|name| find(name).unwrap()) {
            let m = forms::body(s.form());
            let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
            let mut open = Vec3::ZERO;
            let mut volume = 0.0;
            for t in m.indices.chunks_exact(3) {
                let [a, b, c] = [p(t[0]), p(t[1]), p(t[2])];
                let n = (b - a).cross(c - a);
                open += n;
                volume += a.dot(b.cross(c)) / 6.0;
                for i in t {
                    let own = skald_asset::unpack_normal(m.vertices[*i as usize].normal);
                    assert!(n.normalize().dot(own) > 0.98, "{} {n} {own}", s.name);
                }
            }
            let whole = std::f32::consts::PI / 6.0 + if s.name == "capsule" { std::f32::consts::PI / 4.0 } else { 0.0 };
            assert!(open.length() < 1e-3 && volume < whole && volume > whole * 0.98, "{} {volume}", s.name);
        }
    }
}
