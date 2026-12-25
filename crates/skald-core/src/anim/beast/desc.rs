use anyhow::{Result, bail};
use glam::Vec3;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Dog,
    Horse,
    Cat,
    Insect,
    Bird,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegDesc {
    pub bones: Vec<String>,
    pub girdle: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatDesc {
    pub bone: String,
    pub at: Vec3,
    #[serde(default = "stirrup")]
    pub stirrup: [f32; 2],
    pub reins: Option<[String; 2]>,
}
fn stirrup() -> [f32; 2] {
    [0.36, 0.72]
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingsDesc {
    pub left: Vec<String>,
    pub right: Vec<String>,
    pub beat: Option<f32>,
    #[serde(default = "fold")]
    pub fold: Vec<f32>,
}
fn fold() -> Vec<f32> {
    vec![72.0, -146.0, 152.0]
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BeastDesc {
    pub kind: Kind,
    pub spine: Vec<String>,
    pub neck: Vec<String>,
    pub head: Option<String>,
    pub jaw: Option<String>,
    pub ears: Vec<String>,
    pub tail: Vec<String>,
    pub legs: Vec<LegDesc>,
    pub trot: Option<f32>,
    pub canter: Option<f32>,
    pub gallop: Option<f32>,
    pub gaits: Option<Vec<String>>,
    pub flex: f32,
    pub carry: [f32; 2],
    pub tail_lift: f32,
    pub long: f32,
    pub seat: Option<SeatDesc>,
    pub swim: Option<f32>,
    pub wings: Option<WingsDesc>,
}
impl Default for BeastDesc {
    fn default() -> Self {
        Self {
            kind: Kind::Dog,
            spine: vec![],
            neck: vec![],
            head: None,
            jaw: None,
            ears: vec![],
            tail: vec![],
            legs: vec![],
            trot: None,
            canter: None,
            gallop: None,
            gaits: None,
            flex: 1.0,
            carry: [0.0; 2],
            tail_lift: 0.0,
            long: 0.0,
            seat: None,
            swim: None,
            wings: None,
        }
    }
}
impl BeastDesc {
    pub fn check(&self) -> Result<()> {
        let at: Vec<f32> = [self.trot, self.canter, self.gallop].into_iter().flatten().collect();
        if at.iter().any(|v| *v <= 0.0) || at.windows(2).any(|w| w[0] >= w[1]) {
            bail!("[beast]: trot, canter and gallop are speeds in m/s, each higher than the one before");
        }
        if self.swim.is_some_and(|v| !(0.0..=4.0).contains(&v)) {
            bail!("[beast]: swim is how deep it lies in the water in hip heights, from 0 (it cannot swim) to 4");
        }
        if self.wings.as_ref().is_some_and(|w| w.left.is_empty() || w.left.len() != w.right.len()) {
            bail!("[beast.wings]: left and right need the same number of bones, from the shoulder to the tip");
        }
        if self.wings.as_ref().and_then(|w| w.beat).is_some_and(|b| b <= 0.0) {
            bail!("[beast.wings]: beat is the number of strokes per second and has to be above 0");
        }
        Ok(())
    }
}
