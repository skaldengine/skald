use super::{
    Country, Used, Waters,
    keep::Shelf,
    known::{Known, Memory},
    material, model,
};
use crate::{assets::Assets, files, scene::SceneDesc};
use anyhow::{Context, Result, ensure};
use skald_land::{Flora, Land, LandDesc, Shell, Sources, desc::BiomeDesc};
use skald_render::{LayerDesc, MaterialDesc, Shade};
use skald_work::Steps;
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Condvar, Mutex, PoisonError},
};

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct GroundShader {
    shader: Option<String>,
    values: Shade,
    snow: Option<f32>,
}
const IDLE: usize = 256 << 20;

type Key = [u64; 2];

struct Kept {
    key: Key,
    last: u64,
    land: Arc<Country>,
}
#[derive(Default)]
pub struct Table {
    done: HashMap<String, Kept>,
    busy: HashSet<Key>,
    used: HashMap<String, Arc<Used>>,
    turn: u64,
    pub(super) memory: Memory,
}
impl Table {
    fn find(&mut self, name: &str, key: Key) -> Option<Arc<Country>> {
        self.turn += 1;
        let k = self.done.get_mut(name).filter(|k| k.key == key)?;
        k.last = self.turn;
        Some(k.land.clone())
    }
    fn last(&self, name: &str) -> Option<(Key, Arc<Country>)> {
        self.done.get(name).map(|k| (k.key, k.land.clone()))
    }
    fn keep(&mut self, name: &str, key: Key, land: Arc<Country>) -> Vec<Kept> {
        self.turn += 1;
        if let Some(u) = &land.used {
            self.used.insert(name.into(), u.clone());
        }
        let old = self.done.insert(name.into(), Kept { key, last: self.turn, land });
        let idle = self.done.iter().filter(|(_, k)| Arc::strong_count(&k.land) == 1);
        let idle = idle.map(|(n, k)| (k.last, k.land.land.bytes(), n.clone())).collect();
        let gone: Vec<Kept> = surplus(idle, IDLE).iter().filter_map(|n| self.done.remove(n)).collect();
        old.into_iter().chain(gone).collect()
    }
}
fn surplus(mut idle: Vec<(u64, usize, String)>, room: usize) -> Vec<String> {
    idle.sort_by_key(|i| std::cmp::Reverse(i.0));
    let mut sum = 0;
    let over = |i: &(u64, usize, String)| {
        let fits = sum + i.1 <= room;
        sum += if fits { i.1 } else { 0 };
        !fits
    };
    idle.into_iter().filter(over).map(|i| i.2).collect()
}
pub type Lands = Arc<(Mutex<Table>, Condvar)>;
struct Busy<'a>(&'a Lands, Key);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner).busy.remove(&self.1);
        self.0.1.notify_all();
    }
}

impl Assets {
    pub fn scene(&self, name: &str) -> Result<SceneDesc> {
        self.scene_with(name, &[])
    }
    pub fn scene_with(&self, name: &str, more: &[String]) -> Result<SceneDesc> {
        let mut s = SceneDesc::load_with(self, name, more)?;
        if let Some(n) = s.land.clone() {
            let at = || format!("scenes/{name}.toml, land");
            ensure!(s.height.is_none(), "{}: a scene has either land or height, not both", at());
            let land = self.land(&n).with_context(at)?;
            land.furnish(self, &mut s).with_context(at)?;
            s.under.0 = Some(land);
        }
        Ok(s)
    }
    pub fn land(&self, name: &str) -> Result<Arc<Country>> {
        let (known, told) = self.known_land(name)?;
        let key = self.land_key(&known);
        let _busy = {
            let mut t = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if let Some(c) = t.find(name, key) {
                    return Ok(c);
                }
                if t.busy.insert(key) || rayon::current_thread_index().is_some() {
                    break Busy(&self.lands, key);
                }
                t = self.lands.1.wait(t).unwrap_or_else(PoisonError::into_inner);
            }
        };
        let old = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner).last(name);
        let c = match old {
            Some((k, old)) if k[0] == key[0] && !old.land.asks_for_plants() => self.replant(&old),
            old => self.make_land(name, told.desc()?, old.as_ref().map(|o| &*o.1)),
        };
        let c = Arc::new(c.with_context(|| format!("lands/{name}.toml"))?);
        let mut t = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner);
        let gone = t.keep(name, key, c.clone());
        drop(t);
        drop(gone);
        Ok(c)
    }
    pub(crate) fn kept_land(&self, name: &str) -> Result<Option<Arc<Country>>> {
        let key = self.land_key(&self.known_land(name)?.0);
        let last = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner).last(name);
        Ok(last.filter(|l| l.0[0] == key[0]).map(|l| l.1))
    }
    pub(crate) fn land_models(&self, name: &str) -> Result<Vec<String>> {
        let known = self.known_land(name)?.0;
        let mut all = known.along.clone();
        let files: Vec<String> = known.biomes.iter().filter(|b| b.1).map(|b| format!("biomes/{}.toml", b.0)).collect();
        all.extend(self.biome_models(&files.iter().map(|f| &f[..]).collect::<Vec<_>>())?);
        Ok(all)
    }
    pub fn biome_models(&self, files: &[&str]) -> Result<BTreeSet<String>> {
        let mut all = BTreeSet::new();
        for f in files {
            let b = BiomeDesc::parse(&self.text(f)?).with_context(|| f.to_string())?;
            all.extend(b.plant.into_iter().flat_map(|p| p.models));
            all.extend(b.grass.into_iter().flat_map(|g| g.models));
        }
        Ok(all)
    }
    fn land_key(&self, k: &Known) -> Key {
        let (mut h, mut plants) = (DefaultHasher::new(), DefaultHasher::new());
        k.says.hash(&mut h);
        for (b, _) in &k.biomes {
            self.text(&format!("biomes/{b}.toml")).unwrap_or_default().hash(&mut plants);
        }
        for f in &k.images {
            crate::assets::stamp(&files::place(&self.game.join("lands"), f)).hash(&mut h);
        }
        [h.finish(), plants.finish()]
    }
    fn replant(&self, old: &Country) -> Result<Country> {
        let mut t = Steps::new();
        let mut land = old.land.bare();
        t.done("copy");
        let flora = Flora::new(&land, |b| self.text(&format!("biomes/{b}.toml")))?;
        land.plant(&flora);
        t.done("plants");
        log::info!("Land {}: new plants on the same ground, {t}", old.name);
        Ok(old.with_plants(land, flora))
    }
    fn make_land(&self, name: &str, d: LandDesc, old: Option<&Country>) -> Result<Country> {
        let mut t = Steps::new();
        let dir = self.game.join("lands");
        let read = |f: &str| files::within(&dir, f).and_then(files::read).with_context(|| format!("lands/{f}"));
        let all = self.list("lands", "toml");
        let shelf = Shelf::new(&self.cook, all.len());
        let mut land = Land::after(d, &Sources { read: &read, keep: Some(&shelf) }, old.map(|c| &*c.land))?;
        t.done("shape");
        let flora = Flora::new(&land, |b| self.text(&format!("biomes/{b}.toml")))?;
        land.plant(&flora);
        t.done("plants");
        let shells: Vec<Shell> = land.shells();
        t.done("caves");
        let (parts, used) = model::write(&self.cook, name, &all, &land, &shells)?;
        t.done("models");
        log::info!("Land {name}: {} m, {} models, {t}", land.desc.size, parts.len());
        let waters = Waters::new(&land)?;
        let used = used.map(Arc::new);
        Ok(Country { used, ..Country::new(name, land, flora, parts, shells, waters) })
    }
    pub(crate) fn land_materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        let mut out = vec![];
        for n in self.list("lands", "toml") {
            for g in &self.known_land(&n)?.0.ground {
                let at = || format!("lands/{n}.toml, [[ground]] '{}', material", g.name);
                let mut layer = g.material.clone();
                ensure!(
                    !layer.contains_key("rain"),
                    "{}: rain does not work on the ground of a land, which always gets wet. Take it out here, it works \
                     on materials of things and roads",
                    at()
                );
                let own =
                    ["shader", "values", "snow"].into_iter().filter_map(|k| Some((k.to_string(), layer.remove(k)?)));
                let own: toml::Table = own.collect();
                let own: GroundShader = toml::Value::Table(own).try_into().with_context(at)?;
                let GroundShader { shader, values, snow } = own;
                let plain = shader.is_some() && !layer.contains_key("set");
                let mut a: LayerDesc = toml::Value::Table(layer).try_into().with_context(at)?;
                if plain {
                    a.set.clear();
                }
                a.hex.get_or_insert(if g.sides { 0.12 } else { 1.0 });
                let m =
                    MaterialDesc { a, shader, values, ground: true, snow: snow.unwrap_or(1.0), ..Default::default() };
                out.push((material(&n, &g.name), m));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_land_nobody_is_on_leaves_when_there_are_too_many() {
        let all = |sizes: &[usize]| -> Vec<(u64, usize, String)> {
            sizes.iter().enumerate().map(|(k, s)| (k as u64, *s, format!("land {k}"))).collect()
        };
        assert!(surplus(all(&[10, 20, 30]), 60).is_empty(), "they fit");
        assert_eq!(surplus(all(&[10, 20, 30]), 50), ["land 0"], "the one from longest ago");
        assert_eq!(surplus(all(&[10, 20, 90]), 50), ["land 2"], "one too large to keep does not cost the others");
    }
}
