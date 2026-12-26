use crate::{FollowDesc, LookDesc};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Pixel,
    Smooth,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Back {
    One([f32; 3]),
    Fade(Vec<[f32; 3]>),
}
impl Back {
    pub fn four(&self) -> [[f32; 3]; 4] {
        match self {
            Back::One(c) => [*c; 4],
            Back::Fade(v) => std::array::from_fn(|i| {
                let t = i as f32 / 3.0 * v.len().saturating_sub(1) as f32;
                let (a, k) = (t.floor() as usize, t.fract());
                let b = (a + 1).min(v.len().saturating_sub(1));
                std::array::from_fn(|c| v.get(a).map_or(0.0, |x| x[c]) * (1.0 - k) + v.get(b).map_or(0.0, |x| x[c]) * k)
            }),
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct CanvasDesc {
    pub style: Style,
    pub height: f32,
    pub texels: f32,
    pub at: [f32; 2],
    pub zoom: f32,
    pub bounds: Option<[f32; 4]>,
    pub follow: Option<FollowDesc>,
    pub gravity: f32,
    pub back: Back,
    pub ambient: [f32; 3],
    pub lit: bool,
    pub light_steps: u32,
    pub soak: f32,
    pub bounce: f32,
    pub haze: [f32; 3],
    pub air: f32,
    pub sun: Option<SunDesc>,
    pub look: LookDesc,
}
impl Default for CanvasDesc {
    fn default() -> Self {
        Self {
            style: Style::Pixel,
            height: 11.25,
            texels: 16.0,
            at: [0.0; 2],
            zoom: 1.0,
            bounds: None,
            follow: None,
            gravity: 30.0,
            back: Back::One([0.01, 0.012, 0.02]),
            ambient: [0.25; 3],
            lit: true,
            light_steps: 0,
            soak: 0.5,
            bounce: 0.6,
            haze: [0.05, 0.07, 0.1],
            air: 0.05,
            sun: None,
            look: LookDesc::default(),
        }
    }
}
impl CanvasDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.height > 0.1, "canvas.height is the visible height in metres, it has to be larger than 0.1");
        ensure!(self.texels >= 1.0, "canvas.texels are picture points per metre, at least 1");
        ensure!((0.05..=20.0).contains(&self.zoom), "canvas.zoom goes from 0.05 to 20");
        if let Some([a, b, c, d]) = self.bounds {
            ensure!(c > a && d > b, "canvas.bounds are [left, bottom, right, top], each side has to be larger");
        }
        if let Back::Fade(v) = &self.back {
            ensure!(!v.is_empty(), "canvas.back needs at least one colour");
        }
        self.follow.as_ref().map_or(Ok(()), |f| f.check())?;
        if let Some(s) = &self.sun {
            ensure!(s.dir[0].hypot(s.dir[1]) > 1e-4, "canvas.sun.dir has no length, use for example [0.5, -1]");
        }
        self.look.check()
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SunDesc {
    pub dir: [f32; 2],
    pub front: f32,
    pub color: [f32; 3],
    pub power: f32,
    pub radius: f32,
    pub shadow: bool,
    pub fog: f32,
}
impl Default for SunDesc {
    fn default() -> Self {
        let (dir, color) = ([0.5, -1.0], [1.0, 0.92, 0.78]);
        Self { dir, front: 0.7, color, power: 1.0, radius: 0.3, shadow: true, fog: 1.0 }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Order,
    Y,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    pub name: String,
    pub parallax: Parallax,
    pub sort: Sort,
    pub lit: f32,
    pub haze: f32,
    pub blur: f32,
    #[serde(deserialize_with = "crate::de::color")]
    pub tint: [f32; 4],
    pub visible: bool,
    pub mirror: String,
    pub mirror_at: Option<f32>,
    pub ripple: f32,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Parallax {
    One(f32),
    Each([f32; 2]),
}
impl Parallax {
    pub fn both(self) -> [f32; 2] {
        match self {
            Parallax::One(p) => [p; 2],
            Parallax::Each(p) => p,
        }
    }
}
pub const MAIN: &str = "main";
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            name: MAIN.into(),
            parallax: Parallax::One(1.0),
            sort: Sort::Order,
            lit: 1.0,
            haze: 0.0,
            blur: 0.0,
            tint: [1.0; 4],
            visible: true,
            mirror: String::new(),
            mirror_at: None,
            ripple: 0.06,
        }
    }
}
impl LayerDesc {
    pub fn complete(mut list: Vec<LayerDesc>) -> Result<Vec<LayerDesc>> {
        for (i, l) in list.iter().enumerate() {
            ensure!(!l.name.is_empty(), "[[layer]] no. {} needs a name", i + 1);
            ensure!(!list[..i].iter().any(|o| o.name == l.name), "there are two layers called '{}'", l.name);
        }
        if !list.iter().any(|l| l.name == MAIN) {
            let at = list.iter().position(|l| l.parallax.both()[0] > 1.0).unwrap_or(list.len());
            list.insert(at, LayerDesc::default());
        }
        ensure!(list.len() <= 64, "there are {} layers, 64 are allowed", list.len());
        for l in list.iter().filter(|l| !l.mirror.is_empty()) {
            let of = list.iter().find(|o| o.name == l.mirror);
            let at = || format!("[[layer]] '{}' mirrors '{}'", l.name, l.mirror);
            ensure!(of.is_some(), "{}, but there is no such layer", at());
            ensure!(of.is_some_and(|o| o.mirror.is_empty()), "{}, which is a mirror itself", at());
        }
        Ok(list)
    }
    pub fn swap(list: &[LayerDesc], at: usize, new: LayerDesc) -> Result<Vec<LayerDesc>> {
        ensure!(new.name == list[at].name, "a layer keeps its name, '{}' cannot become '{}'", list[at].name, new.name);
        let mut all = list.to_vec();
        all[at] = new;
        Self::complete(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn main_layer_lies_before_the_front() {
        let l = |n: &str, p| LayerDesc { name: n.into(), parallax: Parallax::One(p), ..Default::default() };
        let v = LayerDesc::complete(vec![l("sky", 0.1), l("front", 1.4)]).unwrap();
        assert_eq!(v.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["sky", "main", "front"]);
        assert!(LayerDesc::complete(vec![l("a", 1.0), l("a", 1.0)]).is_err());
    }
    #[test]
    fn a_mirror_needs_a_layer_that_is_none() {
        let l = |n: &str, of: &str| LayerDesc { name: n.into(), mirror: of.into(), ..Default::default() };
        assert!(LayerDesc::complete(vec![l("lake", "main")]).is_ok());
        assert!(LayerDesc::complete(vec![l("lake", "sea")]).is_err());
        assert!(LayerDesc::complete(vec![l("lake", "main"), l("ice", "lake")]).is_err());
    }
    #[test]
    fn gradients_have_four_stops() {
        let b = Back::Fade(vec![[0.0; 3], [3.0; 3]]).four();
        assert!((b[1][0] - 1.0).abs() < 1e-5 && b[3][2] == 3.0);
    }
}
