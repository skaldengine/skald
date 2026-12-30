use crate::assets::Assets;
use anyhow::{Result, ensure};
use skald_land::{
    LandDesc,
    desc::{GroundDesc, LayerKind},
};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, PoisonError},
};

type Texts = Vec<(String, String)>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reads {
    pub texts: u32,
    pub parsed: u32,
}
#[derive(Default)]
pub(super) struct Memory {
    all: HashMap<String, Arc<Known>>,
    reads: Reads,
}
pub(super) struct Known {
    text: u64,
    pub says: u64,
    pub biomes: Vec<(String, bool)>,
    pub images: Vec<String>,
    pub along: Vec<String>,
    pub ground: Vec<GroundDesc>,
    wet: bool,
}
impl Known {
    fn new(text: u64, d: &mut LandDesc) -> Self {
        let mut h = DefaultHasher::new();
        let ground = d.ground.clone();
        d.ground.iter_mut().for_each(|g| drop_numbers(&mut g.material));
        toml::to_string(d).unwrap_or_default().hash(&mut h);
        d.ground.clone_from(&ground);
        let along = d.spline.iter().flat_map(|s| &s.place).map(|p| &p.model).filter(|m| !m.is_empty());
        let images = d.layer.iter().filter(|l| l.kind == LayerKind::Image).map(|l| l.file.clone());
        let wet = |k: &LayerKind| matches!(k, LayerKind::Lake | LayerKind::River);
        Self {
            text,
            says: h.finish(),
            biomes: d.biome.iter().map(|b| (b.file.clone(), !b.off)).collect(),
            images: images.collect(),
            along: along.cloned().collect(),
            ground,
            wet: d.sea.is_some() || d.layer.iter().any(|l| wet(&l.kind)),
        }
    }
}
fn drop_numbers(t: &mut toml::Table) {
    t.retain(|_, v| !is_number(v));
    t.iter_mut().filter_map(|(_, v)| v.as_table_mut()).for_each(drop_numbers);
}
fn is_number(v: &toml::Value) -> bool {
    match v {
        toml::Value::Integer(_) | toml::Value::Float(_) => true,
        toml::Value::Array(a) => !a.is_empty() && a.iter().all(is_number),
        _ => false,
    }
}
pub(super) enum Told {
    Read(Texts),
    Parsed(Box<LandDesc>),
}
impl Told {
    pub fn desc(self) -> Result<LandDesc> {
        match self {
            Self::Read(texts) => LandDesc::parse(&texts),
            Self::Parsed(d) => Ok(*d),
        }
    }
}

impl Assets {
    pub fn land_files(&self, name: &str) -> Vec<String> {
        let mut v = vec![format!("lands/{name}.toml")];
        v.extend(self.below(&format!("lands/{name}"), "toml"));
        v
    }
    pub fn land_desc(&self, name: &str) -> Result<LandDesc> {
        LandDesc::parse(&self.land_texts(name)?)
    }
    fn land_texts(&self, name: &str) -> Result<Texts> {
        ensure!(!crate::FLAT, "the land '{name}' is 3D, and this program plays 2D scenes only");
        self.packs.allows(&format!("lands/{name}.toml"))?;
        ensure!(
            self.has(&format!("lands/{name}.toml")),
            "there is no land '{name}'. Available in lands/: {}",
            self.list("lands", "toml").join(", ")
        );
        self.with_memory(|m| m.reads.texts += 1);
        self.land_files(name).into_iter().map(|f| Ok((f.clone(), self.text(&f)?))).collect()
    }
    fn with_memory<R>(&self, f: impl FnOnce(&mut Memory) -> R) -> R {
        f(&mut self.lands.0.lock().unwrap_or_else(PoisonError::into_inner).memory)
    }
    pub(super) fn known_land(&self, name: &str) -> Result<(Arc<Known>, Told)> {
        let texts = self.land_texts(name)?;
        let mut h = DefaultHasher::new();
        texts.hash(&mut h);
        let text = h.finish();
        if let Some(k) = self.with_memory(|m| m.all.get(name).filter(|k| k.text == text).cloned()) {
            return Ok((k, Told::Read(texts)));
        }
        self.with_memory(|m| m.reads.parsed += 1);
        let mut d = LandDesc::parse(&texts)?;
        let known = Arc::new(Known::new(text, &mut d));
        self.with_memory(|m| m.all.insert(name.into(), known.clone()));
        Ok((known, Told::Parsed(Box::new(d))))
    }
    pub(crate) fn is_wet_land(&self, name: &str) -> bool {
        self.known_land(name).is_ok_and(|k| k.0.wet)
    }
    pub fn land_reads(&self) -> Reads {
        self.with_memory(|m| m.reads)
    }
}
