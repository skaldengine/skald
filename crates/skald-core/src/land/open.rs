//! Ein Land aus seinen Dateien. Dasselbe rechnet niemand zweimal.
use super::{Country, Waters, keep::Shelf, material, model};
use crate::{assets::Assets, files, scene::SceneDesc};
use anyhow::{Context, Result, ensure};
use skald_land::{
    Flora, Land, LandDesc, Shell, Sources,
    desc::{BiomeDesc, LayerKind},
};
use skald_render::{LayerDesc, MaterialDesc, Shade};
use skald_work::Instant;
use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Condvar, Mutex, PoisonError},
};

/// Ein Shader des Spiels auf einem Boden, steht in dessen `material`
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct GroundShader {
    shader: Option<String>,
    values: Shade,
}
/// So viel Speicher dürfen die Raster von Ländern belegen, auf denen gerade niemand ist: Wer zurückkommt, ist gleich da
const IDLE: usize = 256 << 20;

/// Ein fertiges Land
struct Kept {
    /// Kennung dessen, woraus es entstand
    key: u64,
    /// Wann zuletzt jemand danach fragte
    last: u64,
    land: Arc<Country>,
}
#[derive(Default)]
pub struct Table {
    done: HashMap<String, Kept>,
    /// Daran rechnet gerade jemand
    busy: HashSet<u64>,
    /// Zählt die Fragen
    turn: u64,
}
impl Table {
    /// Ein fertiges Land, wenn es noch das richtige ist
    fn find(&mut self, name: &str, key: u64) -> Option<Arc<Country>> {
        self.turn += 1;
        let k = self.done.get_mut(name).filter(|k| k.key == key)?;
        k.last = self.turn;
        Some(k.land.clone())
    }
    /// Ein neues Land aufnehmen. Zurück kommen alle, die dafür gehen: aus der Hand legen erst ohne das Schloss
    fn keep(&mut self, name: &str, key: u64, land: Arc<Country>) -> Vec<Kept> {
        self.turn += 1;
        let old = self.done.insert(name.into(), Kept { key, last: self.turn, land });
        let idle = self.done.iter().filter(|(_, k)| Arc::strong_count(&k.land) == 1);
        let idle = idle.map(|(n, k)| (k.last, k.land.land.bytes(), n.clone())).collect();
        let gone: Vec<Kept> = surplus(idle, IDLE).iter().filter_map(|n| self.done.remove(n)).collect();
        old.into_iter().chain(gone).collect()
    }
}
/// Wer gehen muss, damit der Rest in `room` passt: Wonach zuletzt jemand fragte, bleibt zuerst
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
/// Länder, die schon jemand gerechnet hat, für alle Kopien der Dateien dieselben
pub type Lands = Arc<(Mutex<Table>, Condvar)>;
/// Solange es das gibt, rechnet jemand an diesem Land
struct Busy<'a>(&'a Lands, u64);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner).busy.remove(&self.1);
        self.0.1.notify_all();
    }
}

impl Assets {
    /// Eine Szene mit allem, was ihr Land in sie stellt: Straßen, Brücken und was an ihnen steht
    pub fn scene(&self, name: &str) -> Result<SceneDesc> {
        let mut s = SceneDesc::load(self, name)?;
        if let Some(n) = s.land.clone() {
            let at = || format!("scenes/{name}.toml, land");
            ensure!(s.height.is_none(), "{}: a scene has either land or height, not both", at());
            self.land(&n).and_then(|c| c.furnish(self, &mut s)).with_context(at)?;
        }
        Ok(s)
    }
    /// Dateien eines Landes, die wichtigste zuerst, Pfade im Ordner des Spiels
    pub fn land_files(&self, name: &str) -> Vec<String> {
        let mut v = vec![format!("lands/{name}.toml")];
        v.extend(self.below(&format!("lands/{name}"), "toml"));
        v
    }
    pub fn land_desc(&self, name: &str) -> Result<LandDesc> {
        self.packs.allows(&format!("lands/{name}.toml"))?;
        ensure!(
            self.has(&format!("lands/{name}.toml")),
            "there is no land '{name}'. Available in lands/: {}",
            self.list("lands", "toml").join(", ")
        );
        let texts = self.land_files(name).into_iter().map(|f| Ok((f.clone(), self.text(&f)?)));
        LandDesc::parse(&texts.collect::<Result<Vec<_>>>()?)
    }
    /// Ein Land, fertig gerechnet. Beim ersten Mal dauert das
    pub fn land(&self, name: &str) -> Result<Arc<Country>> {
        let d = self.land_desc(name)?;
        let key = self.land_key(&d);
        let _busy = {
            let mut t = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if let Some(c) = t.find(name, key) {
                    return Ok(c);
                }
                // Welt und Bedarf einer Szene fragen zugleich: Der Zweite wartet, statt dasselbe zu rechnen. Ein Faden
                // von rayon darf das nicht, vielleicht braucht ihn der Erste
                if t.busy.insert(key) || rayon::current_thread_index().is_some() {
                    break Busy(&self.lands, key);
                }
                t = self.lands.1.wait(t).unwrap_or_else(PoisonError::into_inner);
            }
        };
        // Ohne das Schloss zu halten: Wer rechnet, benutzt alle Kerne
        let c = Arc::new(self.make_land(name, d).with_context(|| format!("lands/{name}.toml"))?);
        let mut t = self.lands.0.lock().unwrap_or_else(PoisonError::into_inner);
        let gone = t.keep(name, key, c.clone());
        drop(t);
        drop(gone);
        Ok(c)
    }
    /// Modelle, die auf einem Land wachsen und an seinen Straßen stehen. Dafür rechnet niemand: Es steht in den Dateien.
    /// Was erst beim Rechnen entsteht, Fahrbahnen und Höhlen, kommt aus [`Country::parts`]
    pub(crate) fn land_models(&self, name: &str) -> Result<Vec<String>> {
        let d = self.land_desc(name)?;
        let along = d.spline.iter().flat_map(|s| &s.place).map(|p| &p.model).filter(|m| !m.is_empty());
        let mut all: Vec<String> = along.cloned().collect();
        for b in d.biome.iter().filter(|b| !b.off) {
            let file = format!("biomes/{}.toml", b.file);
            let b = BiomeDesc::parse(&self.text(&file)?).with_context(|| file)?;
            all.extend(b.plant.into_iter().flat_map(|p| p.models));
            all.extend(b.grass.into_iter().flat_map(|g| g.models));
        }
        Ok(all)
    }
    fn land_key(&self, d: &LandDesc) -> u64 {
        let mut h = DefaultHasher::new();
        toml::to_string(d).unwrap_or_default().hash(&mut h);
        for b in &d.biome {
            self.text(&format!("biomes/{}.toml", b.file)).unwrap_or_default().hash(&mut h);
        }
        for l in d.layer.iter().filter(|l| l.kind == LayerKind::Image) {
            crate::assets::stamp(&files::place(&self.game.join("lands"), &l.file)).hash(&mut h);
        }
        h.finish()
    }
    fn make_land(&self, name: &str, d: LandDesc) -> Result<Country> {
        let t = Instant::now();
        let dir = self.game.join("lands");
        let read = |f: &str| files::within(&dir, f).and_then(files::read).with_context(|| format!("lands/{f}"));
        let all = self.list("lands", "toml");
        let shelf = Shelf::new(&self.cook, all.len());
        let mut land = Land::new(d, &Sources { read: &read, keep: Some(&shelf) })?;
        let flora = Flora::new(&land, |b| self.text(&format!("biomes/{b}.toml")))?;
        land.plant(&flora);
        let shells: Vec<Shell> = land.volumes.iter().map(|v| land.shell(v)).collect();
        let parts = model::write(&self.cook, name, &all, &land, &shells)?;
        log::info!("Land {name}: {} m, {} models, {:.2} s", land.desc.size, parts.len(), t.elapsed().as_secs_f32());
        let waters = Waters::new(&land)?;
        Ok(Country::new(name, land, flora, parts, shells, waters))
    }
    /// Materialien der Böden aller Länder
    pub(crate) fn land_materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        let mut out = vec![];
        for n in self.list("lands", "toml") {
            for g in self.land_desc(&n)?.ground {
                let at = || format!("lands/{n}.toml, [[ground]] '{}', material", g.name);
                let mut layer = g.material.clone();
                let own = ["shader", "values"].into_iter().filter_map(|k| Some((k.to_string(), layer.remove(k)?)));
                let own: toml::Table = own.collect();
                let GroundShader { shader, values } = toml::Value::Table(own).try_into().with_context(at)?;
                // Wer keine Textur nennt und selbst malt, bekommt keine
                let plain = shader.is_some() && !layer.contains_key("set");
                let mut a: LayerDesc = toml::Value::Table(layer).try_into().with_context(at)?;
                if plain {
                    a.set.clear();
                }
                // Ohne sichtbare Wiederholung. Fels wird kaum gedreht, seine Schichten liegen
                a.hex.get_or_insert(if g.sides { 0.12 } else { 1.0 });
                let m = MaterialDesc { a, shader, values, ground: true, ..Default::default() };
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
