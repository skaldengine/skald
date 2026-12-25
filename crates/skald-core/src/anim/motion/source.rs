use super::{BoneClip, Reach, moves::Facts};
use glam::{Vec2, Vec3};
use skald_asset::motion::{BonePose, Spot};

#[derive(Clone, Copy, Debug, Default)]
pub struct Go {
    pub want: Vec3,
    pub accel: f32,
    pub face: Option<f32>,
    pub up: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    pub dt: f32,
    pub vel: Vec3,
    pub want: Vec3,
    pub accel: f32,
    pub face: f32,
    pub turn: f32,
    pub grounded: bool,
    pub up: f32,
    pub slope: f32,
    pub brisk: f32,
    pub aim: Vec2,
    pub drift: Spot,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoleState {
    pub down: bool,
    pub air: f32,
    pub left: f32,
    pub land: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Hand(usize),
    Foot(usize),
}
pub struct Playing<'a> {
    pub clip: &'a BoneClip,
    pub from: f32,
    pub to: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub state: String,
    pub take: String,
    pub t: f32,
    pub cost: f32,
    pub want: Vec<Spot>,
    pub have: Vec<Spot>,
}

pub trait Twin {
    fn twin(&self) -> Box<dyn PoseSource>;
}
impl<T: PoseSource + Clone + 'static> Twin for T {
    fn twin(&self) -> Box<dyn PoseSource> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn PoseSource> {
    fn clone(&self) -> Self {
        (**self).twin()
    }
}

pub trait PoseSource: Send + Sync + Twin {
    fn step(&mut self, d: &Drive) -> Spot;
    fn pose(&self, out: &mut BonePose);
    fn cut(&self) -> Option<f32> {
        None
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        None
    }
    fn goals(&self) -> &[(Limb, Reach)] {
        &[]
    }
    fn may_drift(&self) -> bool {
        false
    }
    fn grip(&self) -> f32 {
        0.0
    }
    fn resting(&self) -> bool {
        false
    }
    fn done(&self) -> bool {
        false
    }
    fn aim_at(&mut self, _f: &Facts) {}
    fn enter(&mut self, _state: &str) -> bool {
        false
    }
    fn set(&mut self, _name: &str, _v: f32) -> bool {
        false
    }
    fn over(&self, _out: &mut BonePose, _spare: &mut BonePose) {}
    fn phase(&self) -> Option<f32> {
        None
    }
    fn set_phase(&mut self, _p: f32) {}
    fn pick_up(&mut self, _a: &BonePose, _b: &BonePose, _way: Spot, _dt: f32) {}
    fn playing(&self) -> Option<Playing<'_>> {
        None
    }
    fn alone(&self) -> bool {
        false
    }
    fn fired(&mut self, _out: &mut Vec<String>) {}
    fn report(&self) -> Report {
        Report::default()
    }
    fn graph(&self) -> Option<serde_json::Value> {
        None
    }
    fn explain(&self) -> serde_json::Value {
        let r = self.report();
        serde_json::json!({ "motion": r.take, "at": (f64::from(r.t) * 100.0).round() / 100.0 })
    }
}
