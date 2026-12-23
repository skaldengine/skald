//! Ein Land aus seinen Dateien. Dasselbe rechnet niemand zweimal.
use super::{Country, Waters, keep::Shelf, material, model};
use crate::{assets::Assets, files, scene::SceneDesc};
use anyhow::{Context, Result, ensure};
use skald_land::{Flora, Land, LandDesc, Shell, Sources, desc::LayerKind};
use skald_render::{LayerDesc, MaterialDesc};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Mutex},
    time::Instant,
};

/// Fertige Länder mit der Kennung dessen, woraus sie entstanden
pub type Lands = Arc<Mutex<HashMap<String, (u64, Arc<Country>)>>>;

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
        if let Some((k, c)) = self.lands.lock().unwrap().get(name)
            && *k == key
        {
            return Ok(c.clone());
        }
        // Ohne das Schloss zu halten: Wer rechnet, benutzt alle Kerne
        let c = Arc::new(self.make_land(name, d).with_context(|| format!("lands/{name}.toml"))?);
        self.lands.lock().unwrap().insert(name.into(), (key, c.clone()));
        Ok(c)
    }
    fn land_key(&self, d: &LandDesc) -> u64 {
        let mut h = DefaultHasher::new();
        toml::to_string(d).unwrap_or_default().hash(&mut h);
        for b in &d.biome {
            self.text(&format!("biomes/{}.toml", b.file)).unwrap_or_default().hash(&mut h);
        }
        for l in d.layer.iter().filter(|l| l.kind == LayerKind::Image) {
            crate::assets::stamp(&self.game.join("lands").join(&l.file)).hash(&mut h);
        }
        h.finish()
    }
    fn make_land(&self, name: &str, d: LandDesc) -> Result<Country> {
        let t = Instant::now();
        let dir = self.game.join("lands");
        let read = |f: &str| files::read(dir.join(f)).with_context(|| format!("lands/{f}"));
        let shelf = Shelf::new(&self.cook);
        let mut land = Land::new(d, &Sources { read: &read, keep: Some(&shelf) })?;
        let flora = Flora::new(&land, |b| self.text(&format!("biomes/{b}.toml")))?;
        land.plant(&flora);
        let shells: Vec<Shell> = land.volumes.iter().map(|v| land.shell(v)).collect();
        let parts = model::write(&self.cook, name, &land, &shells)?;
        log::info!("Land {name}: {} m, {} models, {:.2} s", land.desc.size, parts.len(), t.elapsed().as_secs_f32());
        let waters = Waters::new(&land)?;
        Ok(Country::new(name, land, flora, parts, shells, waters))
    }
    /// Materialien der Böden aller Länder
    pub(crate) fn land_materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        let mut out = vec![];
        for n in self.list("lands", "toml") {
            for g in self.land_desc(&n)?.ground {
                let mut a: LayerDesc = toml::Value::Table(g.material)
                    .try_into()
                    .with_context(|| format!("lands/{n}.toml, [[ground]] '{}', material", g.name))?;
                // Ohne sichtbare Wiederholung. Fels wird kaum gedreht, seine Schichten liegen
                a.hex.get_or_insert(if g.sides { 0.12 } else { 1.0 });
                out.push((material(&n, &g.name), MaterialDesc { a, ..Default::default() }));
            }
        }
        Ok(out)
    }
}
