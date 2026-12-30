use super::LayerDesc;
use crate::gpu_types::{LayerGpu, MaterialGpu, StackGpu, TermGpu};
use anyhow::{Result, ensure};
use bytemuck::Zeroable;
use serde::{Deserialize, Serialize};

pub const MOST_LAYERS: usize = 8;
const MOST_TERMS: usize = 4;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct StackDesc {
    pub a: LayerDesc,
    #[serde(rename = "where")]
    pub place: Vec<TermDesc>,
    pub blend: f32,
    pub amount: f32,
    pub coat: f32,
    pub lip: f32,
    pub cloth: bool,
    pub far: f32,
}
impl Default for StackDesc {
    fn default() -> Self {
        Self {
            a: Default::default(),
            place: vec![],
            blend: 4.0,
            amount: 1.0,
            coat: 0.0,
            lip: 0.0,
            cloth: false,
            far: 0.0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TermDesc {
    pub by: By,
    pub from: f32,
    pub to: f32,
    #[serde(default = "one")]
    pub size: f32,
}
fn one() -> f32 {
    1.0
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Ground,
    Slope,
    Cavity,
    Edge,
    Noise,
    Red,
    Green,
    Blue,
    Alpha,
    Picture,
    Relief,
    Wet,
    Snow,
    Seed,
}

pub(super) fn check(name: &str, d: &[StackDesc]) -> Result<()> {
    ensure!(d.len() <= MOST_LAYERS, "Material '{name}': {} layers, at most {MOST_LAYERS} are possible", d.len());
    for (i, l) in d.iter().enumerate() {
        let n = i + 1;
        ensure!(
            l.place.len() <= MOST_TERMS,
            "Material '{name}': layer {n} has {} conditions in 'where', at most {MOST_TERMS} are possible",
            l.place.len()
        );
        ensure!(
            l.far >= 0.0 && l.far.is_finite(),
            "Material '{name}': layer {n}: 'far' is the distance in metres at which the layer ends. It has to be above \
             0, or 0 for a layer that never ends, it is {}",
            l.far
        );
        for t in &l.place {
            ensure!(t.from != t.to, "Material '{name}': layer {n}: 'from' and 'to' of a condition must differ");
            ensure!(t.size > 0.0, "Material '{name}': layer {n}: 'size' of a condition must be above 0");
        }
    }
    Ok(())
}

pub(super) fn ends(d: &[StackDesc]) -> f32 {
    if d.iter().any(|l| l.far == 0.0) { 0.0 } else { d.iter().map(|l| l.far).fold(0.0, f32::max) }
}

pub(super) fn row(d: &StackDesc, a: LayerGpu) -> MaterialGpu {
    let mut s = StackGpu { a, sharp: d.blend, amount: d.amount.clamp(0.0, 1.0), coat: d.coat, ..Zeroable::zeroed() };
    s.flags = d.a.uv as u32 | (d.cloth as u32) << 1;
    s.terms = d.place.len() as u32;
    s.lip = d.lip.clamp(0.0, 1.0);
    s.far = d.far;
    for (o, t) in s.term.iter_mut().zip(&d.place) {
        *o = TermGpu { by: t.by as u32, from: t.from, scale: 1.0 / (t.to - t.from), size: 1.0 / t.size };
    }
    let mut m = MaterialGpu::zeroed();
    bytemuck::bytes_of_mut(&mut m)[..size_of::<StackGpu>()].copy_from_slice(bytemuck::bytes_of(&s));
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layers_are_checked_and_packed() {
        let t = TermDesc { by: By::Ground, from: 0.5, to: 0.0, size: 1.0 };
        let mut d = StackDesc { place: vec![t], ..Default::default() };
        assert!(check("x", &[d.clone()]).is_ok());
        assert!(check("x", &vec![d.clone(); 9]).is_err());
        let r = row(&d, Zeroable::zeroed());
        let s: StackGpu = *bytemuck::from_bytes(&bytemuck::bytes_of(&r)[..size_of::<StackGpu>()]);
        assert_eq!((s.terms, s.term[0].from, s.term[0].scale), (1, 0.5, -2.0));
        d.place[0].to = 0.5;
        assert!(check("x", &[d]).is_err());
    }
    #[test]
    fn a_material_ends_with_its_last_layer_and_never_if_one_of_them_does_not() {
        let of = |far: &[f32]| far.iter().map(|f| StackDesc { far: *f, ..Default::default() }).collect::<Vec<_>>();
        assert_eq!([ends(&[]), ends(&of(&[25.0, 40.0, 8.0])), ends(&of(&[25.0, 0.0]))], [0.0, 40.0, 0.0]);
        assert!(check("x", &of(&[0.0, 25.0])).is_ok());
        for wrong in [-3.0, f32::NAN, f32::INFINITY] {
            let says = check("x", &of(&[25.0, wrong])).unwrap_err().to_string();
            assert!(says.starts_with("Material 'x': layer 2: 'far' is the distance"), "{says}");
        }
        let r = row(&of(&[25.0])[0], Zeroable::zeroed());
        let s: StackGpu = *bytemuck::from_bytes(&bytemuck::bytes_of(&r)[..size_of::<StackGpu>()]);
        assert_eq!(s.far, 25.0);
    }
}
