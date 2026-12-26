use serde::Deserialize;
use std::str::FromStr;

#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BuildInfo {
    pub split: Split,
    pub max_size: MaxSize,
    pub icon: String,
    pub textures: Edge,
    pub leave_out: Vec<String>,
    pub web: WebInfo,
}
#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct WebInfo {
    pub about: String,
    pub picture: String,
    pub download: String,
}
#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Split {
    None,
    #[default]
    Scenes,
    Kinds,
    Loose,
    Single,
}
impl FromStr for Split {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Self::deserialize(toml::Value::String(s.into())).map_err(|e: toml::de::Error| e.message().into())
    }
}

#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(try_from = "String")]
pub struct MaxSize(pub Option<u64>);
impl FromStr for MaxSize {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        if s == "none" {
            return Ok(Self(None));
        }
        let (n, unit) = s.split_at(s.find(|c: char| c.is_alphabetic()).unwrap_or(s.len()));
        let k = [("MB", 1e6), ("GB", 1e9), ("MiB", 1024f64.powi(2)), ("GiB", 1024f64.powi(3))]
            .into_iter()
            .find(|u| u.0.eq_ignore_ascii_case(unit));
        match (n.trim().parse::<f64>(), k) {
            (Ok(n), Some((_, k))) if (1e6..1e15).contains(&(n * k)) => Ok(Self(Some((n * k) as u64))),
            _ => Err(format!("'{s}' is not a size of at least 1 MB. Write it like 1900MB or 1.9GB, or none")),
        }
    }
}
impl TryFrom<String> for MaxSize {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        s.parse()
    }
}

#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(try_from = "u32")]
pub struct Edge(pub Option<u32>);
impl TryFrom<u32> for Edge {
    type Error = String;
    fn try_from(n: u32) -> Result<Self, String> {
        match n {
            0 => Ok(Self(None)),
            256..=16384 if n.is_power_of_two() => Ok(Self(Some(n))),
            _ => Err(format!("{n} is not a size for textures. Use 512, 1024, 2048 or 4096, or 0 to leave them alone")),
        }
    }
}
impl FromStr for Edge {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        s.parse::<u32>().map_err(|_| format!("'{s}' is not a number"))?.try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_and_ways() {
        let n = |s: &str| s.parse::<MaxSize>().map(|m| m.0);
        assert_eq!((n("1900MB"), n("1.5 GB"), n("none")), (Ok(Some(1_900_000_000)), Ok(Some(1_500_000_000)), Ok(None)));
        assert_eq!(n("2GiB"), Ok(Some(2 << 30)));
        assert!(["", "12", "5KB", "0MB", "-3GB", "NaNGB", "viel"].iter().all(|s| n(s).is_err()));
        assert_eq!("kinds".parse(), Ok(Split::Kinds));
        assert!("halb".parse::<Split>().unwrap_err().contains("scenes"));
        let b: BuildInfo = toml::from_str("split = \"none\"\nmax_size = \"700MB\"").unwrap();
        assert_eq!((b.split, b.max_size.0), (Split::None, Some(700_000_000)));
        assert!(toml::from_str::<BuildInfo>("max_size = \"7\"").unwrap_err().message().contains("1900MB"));
        let b: BuildInfo = toml::from_str("[web]\nabout = \"Find the mill\"\npicture = \"art.png\"").unwrap();
        assert_eq!((&*b.web.about, &*b.web.picture, &*b.web.download), ("Find the mill", "art.png", ""));
        let b: BuildInfo = toml::from_str("textures = 2048\nleave_out = [\"probe\"]").unwrap();
        assert_eq!((b.textures, &*b.leave_out), (Edge(Some(2048)), &["probe".to_string()][..]));
        assert_eq!(("0".parse(), "1024".parse()), (Ok(Edge(None)), Ok(Edge(Some(1024)))));
        assert!(["3000", "64", "-1", "x"].iter().all(|s| s.parse::<Edge>().is_err()));
    }
}
