use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpotDesc {
    #[serde(default)]
    pub name: String,
    pub kind: String,
    pub pos: Vec3,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub clip: String,
    #[serde(default)]
    pub begin: String,
    #[serde(default)]
    pub finish: String,
    #[serde(default)]
    pub tool: String,
    #[serde(default = "hand")]
    pub bone: String,
    #[serde(default = "one")]
    pub places: u32,
    #[serde(default)]
    pub ring: f32,
    #[serde(default = "stay")]
    pub stay: [f32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<[f32; 2]>,
    #[serde(default)]
    pub only: Vec<String>,
    #[serde(default)]
    pub inside: bool,
    #[serde(default)]
    pub tags: Vec<String>,
}
fn one() -> u32 {
    1
}
fn hand() -> String {
    "hand".into()
}
fn stay() -> [f32; 2] {
    [6.0, 16.0]
}
pub(super) fn clock(h: [f32; 2]) -> bool {
    h.iter().all(|h| (0.0..=24.0).contains(h))
}
impl SpotDesc {
    pub(super) fn check(&self, at: &str) -> Result<()> {
        let name = if self.name.is_empty() { &self.kind } else { &self.name };
        ensure!(self.open.is_none_or(clock), "{at}: open of the spot '{name}' are two times from 0 to 24");
        ensure!(self.stay[0] <= self.stay[1], "{at}: stay of the spot '{name}' has to be [from, to]");
        ensure!(self.places > 0, "{at}: the spot '{name}' needs at least one place");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::NavDesc;
    #[test]
    fn a_spot_says_when_and_for_whom_it_is() {
        let read = |t: &str| {
            let n: NavDesc = toml::from_str(t).unwrap();
            n.check("s").map(|()| n).map_err(|e| e.to_string())
        };
        let n = read("day = 60\n[[spot]]\nkind = \"shop\"\npos = [0, 0, 0]\nopen = [22, 4]\nonly = [\"ada\"]").unwrap();
        assert_eq!((n.spot[0].open, n.spot[0].places, n.day, n.hour), (Some([22.0, 4.0]), 1, 60.0, None));
        let bad = read("[[spot]]\nname = \"bench\"\nkind = \"sit\"\npos = [0, 0, 0]\nopen = [8, 30]");
        assert_eq!(bad.unwrap_err(), "scenes/s.toml, [nav]: open of the spot 'bench' are two times from 0 to 24");
        let bad = read("[[door]]\nname = \"gate\"\nhours = [-1, 4]").unwrap_err();
        assert_eq!(bad, "scenes/s.toml, [nav]: hours of the door 'gate' are two times from 0 to 24");
    }
}
