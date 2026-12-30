use super::{Assets, Load, Needs};
use crate::scene::SceneDesc;
use anyhow::{Context, Result};
use skald_asset::{Format, MeshInfo, Texture, apart};
use skald_render::{LOAD, Renderer};
use skald_work::{Instant, alone};
use std::{collections::BTreeSet, sync::Arc};

pub type Skies = Vec<(String, Texture)>;

impl Assets {
    pub fn evict(&self, r: &mut Renderer, n: &Needs) {
        let sets: Vec<_> = r.res.sets.keys().filter(|s| !n.sets.contains(*s)).cloned().collect();
        sets.iter().for_each(|s| r.res.drop_set(s));
        let models: Vec<_> = r.res.mesh_ids.keys().filter(|m| !n.models.contains(*m)).cloned().collect();
        models.iter().for_each(|m| r.res.drop_mesh(m));
    }

    pub fn upload_basics(&mut self, r: &mut Renderer, models: &BTreeSet<String>, skies: Skies) -> Result<()> {
        self.load_infos(models)?;
        self.upload_tables(r)?;
        self.put_skies(r, skies)?;
        self.upload_luts(r)?;
        self.upload_volumes(r)?;
        r.res.partial = true;
        r.res.set_materials(&self.materials()?)
    }
    pub fn upload(&mut self, r: &mut Renderer, need: &Needs) -> Result<()> {
        self.upload_tables(r)?;
        let mats = self.materials()?;
        self.upload_sets(r, &need.sets)?;
        r.res.partial = self.info.load == Load::Scene;
        r.res.set_materials(&mats)?;
        self.upload_skies(r)?;
        self.upload_luts(r)?;
        self.upload_volumes(r)?;
        self.upload_models(r, &need.models)?;
        if self.info.load == Load::Scene {
            let all = self.all_models()?;
            self.load_infos(&all)?;
        }
        r.res.commit()
    }
    fn upload_sets(&self, r: &mut Renderer, sets: &BTreeSet<String>) -> Result<()> {
        let todo: Vec<_> = sets.iter().filter(|s| !r.res.sets.contains_key(*s)).collect();
        LOAD.begin(2, todo.len());
        for c in todo.chunks(4) {
            let t: Vec<_> = apart(c, |n| self.set(n).inspect(|_| LOAD.step()))?;
            for (n, t) in c.iter().zip(&t) {
                r.res.set(n, t)?;
            }
        }
        Ok(())
    }
    fn upload_models(&mut self, r: &mut Renderer, models: &BTreeSet<String>) -> Result<()> {
        let new: Vec<_> = models.iter().filter(|m| !r.res.mesh_ids.contains_key(*m)).collect();
        LOAD.begin(3, new.len());
        for c in new.chunks(6) {
            let t: Vec<_> = apart(c, |n| self.mesh(n).inspect(|_| LOAD.step()))?;
            for (n, m) in c.iter().zip(t) {
                self.models.insert((*n).clone(), Arc::new(m.info.clone()));
                r.res.mesh(n, m)?;
            }
        }
        Ok(())
    }

    pub fn skies(&self) -> Result<BTreeSet<String>> {
        Ok(self
            .list("scenes", "toml")
            .iter()
            .map(|s| Ok(SceneDesc::head(self, s)?.env.sky_image))
            .collect::<Result<BTreeSet<_>>>()?
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect())
    }
    pub fn upload_skies(&self, r: &mut Renderer) -> Result<()> {
        let new = self.read_skies(|s| !r.skies.contains_key(s))?;
        self.put_skies(r, new)
    }
    pub fn read_skies(&self, want: impl Fn(&str) -> bool) -> Result<Skies> {
        let new: Vec<_> = self.skies()?.into_iter().filter(|s| want(s)).collect();
        apart(&new, |s| Ok((s.clone(), self.cook.sky(s)?)))
    }
    fn put_skies(&self, r: &mut Renderer, skies: Skies) -> Result<()> {
        for (s, t) in skies {
            let id = r.res.texture(&format!("sky {s}"), &t)?;
            r.skies.insert(s, (id, [t.mean[0], t.mean[1], t.mean[2]]));
        }
        self.upload_lamp_pictures(r)
    }

    pub fn upload_example(&self, r: &mut Renderer, scene: &str) -> Result<()> {
        if !self.packs.is_example(scene) {
            return Ok(());
        }
        let d = SceneDesc::head(self, scene)?;
        if !d.is_flat() && r.fire_tex.is_none() && self.is_flat_game() {
            self.upload_fire(r)?;
        }
        self.put_volumes(r, self.example_volumes(scene)?)?;
        let sky = d.env.sky_image;
        if sky.is_empty() || r.skies.contains_key(&sky) {
            return Ok(());
        }
        let t = self.cook.sky(&sky)?;
        self.put_skies(r, vec![(sky, t)])
    }

    pub fn upload_luts(&self, r: &mut Renderer) -> Result<()> {
        for n in self.list("luts", "cube") {
            let file = format!("luts/{n}.cube");
            let text = self.text(&file)?;
            let key = text.bytes().fold(7u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
            if r.luts.get(&n).is_some_and(|l| l.1 == key) {
                continue;
            }
            let t = skald_asset::parse_cube(&text).with_context(|| file)?;
            let id = r.res.texture(&format!("lut {n}"), &t)?;
            if let Some(old) = r.luts.insert(n, (id, key)) {
                r.res.drop_texture(old.0);
            }
        }
        Ok(())
    }

    pub(crate) fn heads(&self, names: &[&String]) -> Result<Vec<MeshInfo>> {
        let one = |n: &&String| self.cook.mesh_info(n);
        if alone() { names.iter().map(one).collect() } else { apart(names, one) }
    }
    pub fn load_infos(&mut self, models: &BTreeSet<String>) -> Result<()> {
        let new: Vec<_> = models.iter().filter(|m| !self.models.contains_key(*m)).cloned().collect();
        let begun = Instant::now();
        let all: Vec<_> = apart(&new, |n| self.cook.mesh_info(n))?;
        let took = begun.elapsed().as_secs_f32();
        if took >= 1.0 {
            log::info!("The files of {} models were opened in {took:.1} s", new.len());
        }
        for (n, i) in new.into_iter().zip(all) {
            if let Some(of) = n.strip_suffix("#0") {
                self.pieces.insert(of.into(), self.cook.cut_from(of));
            }
            self.models.insert(n, Arc::new(i));
        }
        Ok(())
    }

    pub fn upload_tables(&self, r: &mut Renderer) -> Result<()> {
        if r.blue_noise != 0 {
            return Ok(());
        }
        r.blue_noise = self.upload_table(r, "blue", Format::Rg8)?;
        r.set_font(&self.cook.table("font", Format::R8)?)?;
        if self.is_flat_game() { Ok(()) } else { self.upload_fire(r) }
    }
    fn upload_table(&self, r: &mut Renderer, n: &str, f: Format) -> Result<u32> {
        r.res.texture(n, &self.cook.table(n, f)?)
    }
}
