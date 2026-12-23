//! Auf die Grafikkarte laden, was gebraucht wird, und wieder herunternehmen, was nicht.
use super::{Assets, Load, Needs};
use crate::effects::EffectDesc;
use crate::{files, scene::SceneDesc};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_asset::{Format, Texture, apart, volume};
use skald_render::{LOAD, Renderer, VolumeTex};
use std::{collections::BTreeSet, sync::Arc};

/// Ausgepackte Himmel mit ihren Namen
pub type Skies = Vec<(String, Texture)>;

/// Kopf von `fire.vol` und `volumes/*.vol`
#[derive(Deserialize)]
struct VolHead {
    size: [u32; 3],
    frames: u32,
    /// Kasten in Metern
    min: [f32; 3],
    max: [f32; 3],
}

impl Assets {
    /// Von der Grafikkarte nehmen, was nicht mehr gebraucht wird.
    pub fn evict(&self, r: &mut Renderer, n: &Needs) {
        let sets: Vec<_> = r.res.sets.keys().filter(|s| !n.sets.contains(*s)).cloned().collect();
        sets.iter().for_each(|s| r.res.drop_set(s));
        let models: Vec<_> = r.res.mesh_ids.keys().filter(|m| !n.models.contains(*m)).cloned().collect();
        models.iter().for_each(|m| r.res.drop_mesh(m));
    }

    /// Was vor allem anderen da sein muss: Tabellen, Himmel, Materialien und die Maße aller Modelle. Netze und Texturen
    /// kommen danach, vom Hintergrund aus.
    /// `skies` hat [`Self::read_skies`] schon gelesen.
    pub fn upload_basics(&mut self, r: &mut Renderer, models: &BTreeSet<String>, skies: Skies) -> Result<()> {
        self.load_infos(models)?;
        self.upload_tables(r)?;
        self.put_skies(r, skies)?;
        self.upload_luts(r)?;
        self.upload_volumes(r)?;
        r.res.partial = true;
        r.res.set_materials(&self.materials()?)
    }
    /// Alles Genannte laden: Netze, Materialien, Texturen, Schrift, Feuer.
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
            // Der Rest wird erst später gezeichnet, aber Skripte und Figuren brauchen die Maße
            let all = self.all_models()?;
            self.load_infos(&all)?;
        }
        r.res.commit()
    }
    fn upload_sets(&self, r: &mut Renderer, sets: &BTreeSet<String>) -> Result<()> {
        let todo: Vec<_> = sets.iter().filter(|s| !r.res.sets.contains_key(*s)).collect();
        LOAD.begin(2, todo.len());
        // Texturen sind groß: vier gleichzeitig reichen, um alle Kerne auszulasten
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

    /// Himmelsbilder aller Szenen dieses Spiels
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
    /// Himmel auspacken, das geht nebeneinander und ohne Karte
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

    /// Farbtabellen aus `luts/`. Geänderte und neue kommen auf die Karte, der Rest bleibt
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

    /// Nur die Kopfdaten laden, für Läufe ohne Grafikkarte.
    pub fn load_infos(&mut self, models: &BTreeSet<String>) -> Result<()> {
        let new: Vec<_> = models.iter().filter(|m| !self.models.contains_key(*m)).cloned().collect();
        let t: Vec<_> = apart(&new, |n| self.cook.mesh_info(n))?;
        for (n, i) in new.into_iter().zip(t) {
            self.models.insert(n, Arc::new(i));
        }
        Ok(())
    }

    /// Was jedes Spiel braucht: blaues Rauschen, Schrift und Feuer
    pub fn upload_tables(&self, r: &mut Renderer) -> Result<()> {
        if r.blue_noise != 0 {
            return Ok(());
        }
        r.blue_noise = self.upload_table(r, "blue", Format::Rg8)?;
        r.font = self.upload_table(r, "font", Format::R8)?;
        if self.is_flat_game() { Ok(()) } else { self.upload_fire(r) }
    }
    fn upload_table(&self, r: &mut Renderer, n: &str, f: Format) -> Result<u32> {
        r.res.texture(n, &self.cook.table(n, f)?)
    }
    fn upload_fire(&self, r: &mut Renderer) -> Result<()> {
        let p = [self.cook.source("fire.vol"), self.cook.cooked.join("fire.vol")];
        let Some(b) = p.iter().find_map(|p| files::read(p).ok()) else { return Ok(()) };
        r.fire_tex = frames(r, "fire", &b).map(|v| (v.first, v.frames))?;
        Ok(())
    }
    /// Volumen, die ein Effekt des Spiels nennt. Einmal geladen bleiben sie
    fn upload_volumes(&self, r: &mut Renderer) -> Result<()> {
        for n in self.volumes()? {
            if r.res.volumes.contains_key(&n) {
                continue;
            }
            let file = format!("volumes/{n}.vol");
            match files::read(&self.cook.source(&file)) {
                Ok(b) => {
                    let v = frames(r, &n, &b).with_context(|| file)?;
                    r.res.volumes.insert(n, v);
                }
                Err(_) => log::warn!("{file} is missing, the effect that names it stays without its smoke"),
            }
        }
        Ok(())
    }
    /// Namen aller Volumen aus `effects/`
    pub fn volumes(&self) -> Result<BTreeSet<String>> {
        Ok(self.effects()?.into_iter().flat_map(|d| d.volume).map(|v| v.file).collect())
    }
    /// Modelle, die Effekte des Spiels werfen
    pub(super) fn thrown_models(&self) -> Result<BTreeSet<String>> {
        let all = self.effects()?.into_iter().flat_map(|d| d.emitter).map(|e| e.model);
        Ok(all.filter(|m| !m.is_empty()).collect())
    }
    fn effects(&self) -> Result<Vec<EffectDesc>> {
        self.list("effects", "toml").iter().map(|n| self.toml(&format!("effects/{n}.toml"))).collect()
    }
}
/// Eine Bilderfolge von Volumen auf die Karte: Kopf als JSON, dann je Punkt Hitze und Ruß
fn frames(r: &mut Renderer, name: &str, b: &[u8]) -> Result<VolumeTex> {
    let n = u32::from_le_bytes(b.get(4..8).context("the file is empty")?.try_into()?) as usize;
    let h: VolHead = serde_json::from_slice(b.get(8..8 + n).context("the file is cut off")?)?;
    let len = (h.size[0] * h.size[1] * h.size[2] * 2) as usize;
    ensure!(b.len() >= 8 + n + len * h.frames as usize && h.frames > 0, "the file is cut off");
    let all =
        (0..h.frames as usize).map(|i| volume(h.size, Format::Rg8, b[8 + n + i * len..8 + n + (i + 1) * len].to_vec()));
    let first = r.res.sequence(name, all)?;
    let wide = (h.max[0] - h.min[0]) / (h.max[1] - h.min[1]);
    Ok(VolumeTex { first, frames: h.frames, wide })
}
