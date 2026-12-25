use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rule {
    #[default]
    Priority,
    Right,
    Stop,
    Lights,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UseDesc {
    #[default]
    Right,
    Left,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SortDesc {
    pub car: String,
    #[serde(default = "one")]
    pub share: f32,
    #[serde(default)]
    pub far: String,
    #[serde(default)]
    pub paint: std::collections::BTreeMap<String, Vec<String>>,
}
fn one() -> f32 {
    1.0
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LayDesc {
    pub name: String,
    pub points: Vec<Vec3>,
    pub closed: bool,
    pub width: Option<f32>,
    pub speed: Option<f32>,
    pub lanes: Option<u32>,
    pub one_way: bool,
    pub priority: i32,
    pub off: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CrossDesc {
    pub at: [f32; 2],
    pub name: String,
    pub rule: Rule,
    pub green: f32,
    pub yellow: f32,
}
impl Default for CrossDesc {
    fn default() -> Self {
        Self { at: [0.0; 2], name: String::new(), rule: Rule::Priority, green: 14.0, yellow: 3.0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LampsDesc {
    pub post: String,
    pub red: String,
    pub yellow: String,
    pub green: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TrafficDesc {
    pub density: f32,
    pub count: Option<u32>,
    pub side: UseDesc,
    pub speed: f32,
    pub seed: u64,
    pub near: f32,
    pub far: f32,
    pub roads: Vec<String>,
    pub car: Vec<SortDesc>,
    pub road: Vec<LayDesc>,
    pub junction: Vec<CrossDesc>,
    pub lamps: LampsDesc,
    pub horn: String,
}
impl Default for TrafficDesc {
    fn default() -> Self {
        Self {
            density: 8.0,
            count: None,
            side: UseDesc::Right,
            speed: 60.0,
            seed: 1,
            near: 90.0,
            far: 450.0,
            roads: vec![],
            car: vec![],
            road: vec![],
            junction: vec![],
            lamps: LampsDesc::default(),
            horn: String::new(),
        }
    }
}
const MOST: u32 = 5000;

impl TrafficDesc {
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let l = &self.lamps;
        self.car.iter().map(|c| &c.far).chain([&l.post, &l.red, &l.yellow, &l.green]).filter(|m| !m.is_empty())
    }
    pub fn check(&self) -> Result<()> {
        ensure!(!self.car.is_empty(), "[traffic] needs at least one [[traffic.car]] with car = \"…\"");
        for c in &self.car {
            ensure!(!c.car.is_empty() && c.share > 0.0, "every [[traffic.car]] needs car and a share above 0");
            let bare = c.paint.iter().find(|p| p.1.is_empty());
            ensure!(
                bare.is_none(),
                "[[traffic.car]] '{}': the list for '{}' in paint is empty",
                c.car,
                bare.unwrap().0
            );
        }
        ensure!(self.density >= 0.0 && self.density <= 100.0, "traffic.density is cars per km of lane, 0 to 100");
        ensure!(self.count.is_none_or(|n| n <= MOST), "traffic.count is at most {MOST}");
        ensure!((5.0..=250.0).contains(&self.speed), "traffic.speed is in km/h, 5 to 250");
        ensure!(
            self.near >= 30.0 && self.far >= self.near,
            "traffic.near is at least 30 m and traffic.far not below it"
        );
        for r in &self.road {
            ensure!(!r.name.is_empty(), "every [[traffic.road]] needs a name");
            let n = r.points.len();
            ensure!(n == 0 || n >= 2 + usize::from(r.closed), "traffic.road '{}' has too few points", r.name);
            ensure!(r.points.iter().all(|p| p.is_finite()), "traffic.road '{}': points are three numbers each", r.name);
            ensure!(r.lanes.is_none_or(|l| (1..=4).contains(&l)), "traffic.road '{}': lanes is 1 to 4", r.name);
            ensure!(r.width.is_none_or(|w| w >= 2.0), "traffic.road '{}': width is at least 2 m", r.name);
            let speed = r.speed.is_none_or(|s| (5.0..=250.0).contains(&s));
            ensure!(speed, "traffic.road '{}': speed is in km/h, 5 to 250", r.name);
        }
        for j in &self.junction {
            ensure!(
                j.green >= 3.0 && j.yellow >= 1.0,
                "traffic.junction: green is at least 3 s and yellow at least 1 s"
            );
        }
        Ok(())
    }
}
