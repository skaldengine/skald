use crate::gpu_types::PaintGpu;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PaintDesc {
    pub color: [f32; 3],
    pub metal: f32,
    pub rough: f32,
    pub flakes: f32,
    pub flake_size: f32,
    pub flip: Option<[f32; 3]>,
    pub coat_rough: f32,
    pub peel: f32,
    pub coat: f32,
    pub sun_rough: f32,
}
const SPOTS: [f32; 4] = [0.1, 0.07, 0.05, 0.0];

impl Default for PaintDesc {
    fn default() -> Self {
        Self {
            color: [0.5; 3],
            metal: 0.75,
            rough: 0.42,
            flakes: 0.5,
            flake_size: 0.0012,
            flip: None,
            coat_rough: 0.03,
            peel: 0.3,
            coat: 0.04,
            sun_rough: 0.1,
        }
    }
}

pub(super) fn row(name: &str, p: &PaintDesc) -> Result<PaintGpu> {
    for (key, v) in
        [("metal", p.metal), ("rough", p.rough), ("flakes", p.flakes), ("coat_rough", p.coat_rough), ("peel", p.peel)]
    {
        ensure!((0.0..=1.0).contains(&v), "Material '{name}': paint.{key} must be between 0 and 1, it is {v}");
    }
    ensure!(
        p.flake_size >= 1e-4 && p.flake_size < 0.1,
        "Material '{name}': paint.flake_size is in metres and must be between 0.0001 and 0.1, it is {}",
        p.flake_size
    );
    ensure!(
        (0.04..=0.09).contains(&p.coat),
        "Material '{name}': paint.coat is the share of light that the clear coat mirrors from the front. It must be \
         between 0.04 and 0.09, it is {}",
        p.coat
    );
    ensure!(
        (0.0..=0.1).contains(&p.sun_rough),
        "Material '{name}': paint.sun_rough must be between 0 (as narrow as coat_rough) and 0.1, it is {}",
        p.sun_rough
    );
    let away = |k: &usize| (SPOTS[*k] - p.sun_rough).abs();
    let spot = (0..SPOTS.len()).min_by(|a, b| away(a).total_cmp(&away(b))).unwrap_or(0);
    let flip = match p.flip {
        Some(f) => [0, 1, 2].map(|i| (f[i] / p.color[i].max(0.004)).min(60.0)),
        None => [1.0 - 0.45 * p.metal; 3],
    };
    Ok(PaintGpu {
        flip,
        metal: p.metal,
        rough: p.rough,
        coat_rough: p.coat_rough,
        flakes: p.flakes,
        flake_size: p.flake_size,
        peel: p.peel,
        coat: ((p.coat - 0.04) * 100.0).round() * SPOTS.len() as f32 + spot as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metallic_darkens_at_the_edge_and_solid_does_not() {
        let edge = |metal| row("x", &PaintDesc { metal, ..Default::default() }).unwrap().flip[0];
        assert!(edge(1.0) < 0.6 && edge(0.0) == 1.0);
    }
    #[test]
    fn flip_is_the_colour_at_the_edge() {
        let p = PaintDesc { color: [0.2, 0.1, 0.0], flip: Some([0.1, 0.3, 0.0]), ..Default::default() };
        let g = row("x", &p).unwrap();
        assert!((g.flip[0] - 0.5).abs() < 1e-5 && (g.flip[1] - 3.0).abs() < 1e-5 && g.flip[2] == 0.0);
    }
    #[test]
    fn the_coat_is_a_number_that_starts_at_the_usual_one() {
        let of = |coat, sun_rough| row("x", &PaintDesc { coat, sun_rough, ..Default::default() }).map(|g| g.coat);
        let all = [(0.04, 0.1), (0.04, 0.0), (0.06, 0.1), (0.08, 0.068), (0.09, 0.0)].map(|(c, s)| of(c, s).unwrap());
        assert_eq!(all, [0.0, 3.0, 8.0, 17.0, 23.0]);
        assert_eq!(row("x", &PaintDesc::default()).unwrap().coat, 0.0);
        assert!([(0.02, 0.1), (0.2, 0.1), (0.04, 0.2), (f32::NAN, 0.1)].into_iter().all(|(c, s)| of(c, s).is_err()));
        let text = include_str!("../../../../shaders/face.slang");
        assert!(text.contains("COATS_AT = 66, COATS = 24;"));
    }
    #[test]
    fn wrong_values_are_named() {
        let e = row("red", &PaintDesc { flake_size: 1.2, ..Default::default() }).unwrap_err().to_string();
        assert!(e.contains("red") && e.contains("flake_size"));
        assert!(row("red", &PaintDesc { metal: 2.0, ..Default::default() }).is_err());
    }
}
