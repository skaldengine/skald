//! Auf die Grafikkarte laden, was gebraucht wird, und wieder herunternehmen, was nicht.
use super::{Assets, Load, Needs};
use crate::{files, scene::SceneDesc};
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde::Deserialize;
use skald_asset::{Format, Texture, cook_single, volume};
use skald_render::{LOAD, Renderer};
use std::{borrow::Cow, collections::BTreeSet, sync::Arc};

/// Kopf von `fire.vol`
#[derive(Deserialize)]
struct FireHead {
    size: [u32; 3],
    frames: u32,
}
impl FireHead {
    /// Größe eines der Volumen
    fn bytes(&self) -> usize {
        self.size.iter().product::<u32>() as usize * 2
    }
}
/// Kopf und Volumen aus `fire.vol`. Die Volumen dürfen gepackt sein
fn fire(b: &[u8]) -> Result<(FireHead, Cow<'_, [u8]>)> {
    ensure!(b.len() > 8 && &b[..4] == b"SKVL", "fire.vol is not a fire. Unpack Skald again.");
    let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
    let (head, rest) = b[8..].split_at_checked(n).context("fire.vol is cut off. Unpack Skald again.")?;
    let h: FireHead = serde_json::from_slice(head)?;
    let packed = rest.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]);
    let all = if packed { Cow::from(zstd::decode_all(rest)?) } else { Cow::from(rest) };
    ensure!(all.len() == h.bytes() * h.frames as usize, "fire.vol is cut off. Unpack Skald again.");
    Ok((h, all))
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
    pub fn upload_basics(&mut self, r: &mut Renderer, models: &BTreeSet<String>) -> Result<()> {
        self.load_infos(models)?;
        self.upload_tables(r)?;
        self.upload_skies(r)?;
        self.upload_luts(r)?;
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
            let t: Vec<_> = c.par_iter().map(|n| self.set(n).inspect(|_| LOAD.step())).collect::<Result<_>>()?;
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
            let t: Vec<_> = c.par_iter().map(|n| self.mesh(n).inspect(|_| LOAD.step())).collect::<Result<_>>()?;
            for (n, m) in c.iter().zip(&t) {
                r.res.mesh(n, m)?;
                self.models.insert((*n).clone(), Arc::new(m.info.clone()));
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
        for s in self.skies()? {
            if !r.skies.contains_key(&s) {
                let t = self.cook.sky(&s)?;
                let id = r.res.texture(&format!("sky {s}"), &t)?;
                r.skies.insert(s, (id, [t.mean[0], t.mean[1], t.mean[2]]));
            }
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
        let t: Vec<_> = new.par_iter().map(|n| self.cook.mesh_info(n)).collect::<Result<_>>()?;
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
        self.upload_fire(r)
    }
    fn upload_table(&self, r: &mut Renderer, n: &str, f: Format) -> Result<u32> {
        let out = self.cook.cooked.join(format!("{n}.skt"));
        let src = self.cook.source(&format!("{n}.png"));
        let t = if files::exists(&src) {
            let mut t = cook_single(&src, f)?;
            t.offsets.truncate(1);
            std::fs::create_dir_all(&self.cook.cooked)?;
            t.save(&out)?;
            t
        } else {
            Texture::load(&out)?
        };
        r.res.texture(n, &t)
    }
    fn upload_fire(&self, r: &mut Renderer) -> Result<()> {
        let p = [self.cook.source("fire.vol"), self.cook.cooked.join("fire.vol")];
        let Some(b) = p.iter().find_map(|p| files::read(p).ok()) else {
            // Ein fertiges Spiel ohne Feuer hat die Datei mit Absicht nicht
            if self.burns() {
                log::warn!(
                    "The game has a fire, but fire.vol is missing: only its light is there. Unpack Skald again."
                );
            }
            return Ok(());
        };
        let (h, b) = fire(&b)?;
        let len = h.bytes();
        let all = (0..h.frames as usize).map(|i| volume(h.size, Format::Rg8, b[i * len..(i + 1) * len].to_vec()));
        r.fire_tex = (r.res.sequence("fire", all)?, h.frames);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fire_of_the_engine_can_be_read() {
        let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fire.vol")).unwrap();
        let (h, all) = fire(&b).unwrap();
        assert_eq!((h.size, h.frames, all.len()), ([56, 112, 56], 48, 33_718_272));
        // Ungepackt geht dieselbe Datei auch, abgeschnitten nicht
        let n = 8 + u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        let raw = [&b[..n], &all[..]].concat();
        assert_eq!(fire(&raw).unwrap().1, all);
        assert!(fire(&raw[..raw.len() - 9]).is_err() && fire(&b[..60]).is_err() && fire(b"RIFF....").is_err());
    }
}
