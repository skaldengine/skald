mod block;
pub(crate) mod check;
mod grow;

pub use block::{BlockDesc, LightDesc, ShapeDesc};
pub use grow::{BiomeDesc, BuildDesc, CaveDesc, OreDesc, PlantDesc, SeatDesc, TreeDesc, TreeForm};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BlocksDesc {
    pub seed: u64,
    pub height: i32,
    pub sea: i32,
    pub far: f32,
    pub near: f32,
    pub rock: String,
    pub water: String,
    pub bed: String,
    pub region: f32,
    pub flow: f32,
    pub block: BTreeMap<String, BlockDesc>,
    pub biome: Vec<BiomeDesc>,
    pub ore: Vec<OreDesc>,
    pub tree: BTreeMap<String, TreeDesc>,
    pub build: Vec<BuildDesc>,
    pub cave: CaveDesc,
}
impl Default for BlocksDesc {
    fn default() -> Self {
        Self {
            seed: 1,
            height: 128,
            sea: 0,
            far: 640.0,
            near: 96.0,
            rock: "stone".into(),
            water: String::new(),
            bed: String::new(),
            region: 260.0,
            flow: 5.0,
            block: BTreeMap::new(),
            biome: vec![],
            ore: vec![],
            tree: BTreeMap::new(),
            build: vec![],
            cave: CaveDesc::default(),
        }
    }
}
impl BlocksDesc {
    pub fn parse(texts: &[(String, String)]) -> Result<Self> {
        let mut all = toml::Table::new();
        for (name, text) in texts {
            let t: toml::Table = text.parse().with_context(|| format!("error in {name}"))?;
            join(&mut all, t, name)?;
        }
        let name = texts.first().map_or("blocks", |t| &t.0);
        let d: Self = match texts {
            [(_, text)] => toml::from_str(text).map_err(anyhow::Error::from),
            _ => toml::Value::Table(all).try_into().map_err(anyhow::Error::from),
        }
        .with_context(|| format!("error in {name}"))?;
        d.check().with_context(|| name.to_string())?;
        Ok(d)
    }
}
fn join(to: &mut toml::Table, from: toml::Table, name: &str) -> Result<()> {
    for (k, v) in from {
        match (to.get_mut(&k), v) {
            (None, v) => {
                to.insert(k, v);
            }
            (Some(toml::Value::Array(a)), toml::Value::Array(b)) => a.extend(b),
            (Some(toml::Value::Table(a)), toml::Value::Table(b)) => {
                for (k2, v) in b {
                    if a.contains_key(&k2) {
                        bail!("{name}: {k}.{k2} is already in another file of this world. Keep one of them");
                    }
                    a.insert(k2, v);
                }
            }
            _ => bail!("{name}: '{k}' is already in another file of this world. Keep one of them"),
        }
    }
    Ok(())
}
