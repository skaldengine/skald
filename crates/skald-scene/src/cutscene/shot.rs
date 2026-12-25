use super::{CutAnim, CutFace, CutLine, CutSound};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Point {
    Thing(String),
    At([f32; 3]),
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Focus {
    Far(f32),
    At(Point),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotDesc {
    pub time: Option<f32>,
    pub from: Option<[f32; 3]>,
    pub to: Option<[f32; 3]>,
    pub look: Option<Point>,
    #[serde(default)]
    pub key: Vec<FlyKey>,
    pub look_off: Option<[f32; 3]>,
    pub look_to: Option<Point>,
    pub look_to_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub fov_to: Option<f32>,
    pub lens: Option<f32>,
    pub lens_to: Option<f32>,
    pub handheld: Option<f32>,
    pub rig: Option<RigDesc>,
    #[serde(default)]
    pub focus_pull: Vec<PullKey>,
    pub name: Option<String>,
    pub when: Option<String>,
    pub go: Option<String>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Point>,
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    pub blur: Option<skald_render::Lens>,
    pub cut: Option<bool>,
    pub blend: Option<f32>,
    pub on: Option<String>,
    pub linear: Option<bool>,
    pub clear: Option<bool>,
    pub fade_in: Option<f32>,
    pub fade_out: Option<f32>,
    pub event: Option<String>,
    #[serde(default)]
    pub anim: Vec<CutAnim>,
    #[serde(default)]
    pub sound: Vec<CutSound>,
    #[serde(default)]
    pub line: Vec<CutLine>,
    #[serde(default)]
    pub face: Vec<CutFace>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlyKey {
    pub t: f32,
    pub pos: Option<[f32; 3]>,
    pub look: Option<Point>,
    pub look_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub lens: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Focus>,
    pub handheld: Option<f32>,
    pub shake: Option<f32>,
    pub event: Option<String>,
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    #[serde(default)]
    pub env: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Span {
    One(f32),
    Two([f32; 2]),
}
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RigKind {
    Dolly,
    Crane,
    Orbit,
    Follow,
    Vertigo,
    Rail,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigDesc {
    pub kind: RigKind,
    pub at: Point,
    pub off: Option<[f32; 3]>,
    pub dist: Option<Span>,
    pub height: Option<Span>,
    pub yaw: Option<Span>,
    pub offset: Option<[f32; 3]>,
    pub size: Option<f32>,
    pub points: Option<Vec<[f32; 3]>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullKey {
    pub t: f32,
    pub at: Point,
    pub time: Option<f32>,
}
impl ShotDesc {
    pub(super) fn check(&self) -> Result<()> {
        if let Some(r) = &self.rig {
            ensure!(self.time.is_some_and(|t| t > 0.0), "needs time");
            ensure!(self.from.is_none() && self.key.is_empty(), "has a rig, so from and key have no effect");
            let rail = r.points.as_ref().is_some_and(|p| p.len() > 1);
            ensure!(r.kind != RigKind::Rail || rail, "needs at least two points for its rail");
        } else if self.key.is_empty() {
            let full = self.time.is_some() && self.from.is_some() && self.look.is_some();
            ensure!(full, "needs time, from and look, or a flight in key, or a rig");
        } else {
            ensure!(
                self.key.iter().filter(|k| k.pos.is_some()).count() > 1,
                "needs at least two points with pos in key"
            );
            ensure!(self.key.windows(2).all(|w| w[0].t < w[1].t), "needs ascending times in key");
        }
        ensure!(self.lens.is_none() || self.fov.is_none(), "has both lens and fov, use one");
        ensure!(
            self.key.iter().all(|k| k.lens.is_none() || k.fov.is_none()),
            "has a point with both lens and fov, use one"
        );
        ensure!(
            self.blend.is_none() || self.cut.is_none(),
            "has both blend and cut, blend already says there is no cut"
        );
        ensure!(
            self.on.is_none() || self.rig.is_none(),
            "has a rig, which follows its thing by itself, so on has no effect"
        );
        ensure!(self.focus_pull.windows(2).all(|w| w[0].t < w[1].t), "needs ascending times in focus_pull");
        Ok(())
    }
}
