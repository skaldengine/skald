//! Bilder aufbereiten: Textursätze der Materialien und Himmel.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Result, bail, ensure};
use rayon::prelude::*;
use skald_asset::{
    Format, SKY_VERSION, TEX_VERSION, Texture, cook_set, cook_set_to, cook_single, cook_sky, make, set_size,
};
use skald_work::Instant;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock},
};

/// Bis zu dieser Kante entsteht ein Satz beim ersten Mal sofort, der Rest nebenher
const SOON: u32 = 512;
/// Zu einem Satz, von dem es erst die kleinen Stufen gibt
#[derive(Default)]
pub(super) struct Turn {
    /// Fertig macht ihn nur einer
    work: Mutex<()>,
    /// Lesen und Austauschen der drei Dateien. Wer liest, schlägt sie zweimal auf und braucht zweimal dieselbe
    files: RwLock<()>,
}

impl Cooker {
    /// Himmel: Rohbild `skies/<name>.hdr` und aufbereitete Datei
    pub fn sky_files(&self, name: &str) -> (PathBuf, PathBuf) {
        let raw = self.source(&format!("skies/{name}.hdr"));
        let out = files::place(&self.target(&raw), &format!("{name}.sky.skt"));
        (raw, out)
    }
    pub fn sky(&self, name: &str) -> Result<Texture> {
        self.packs.allows(&format!("skies/{name}.hdr"))?;
        let (raw, out) = self.sky_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "Sky '{name}' does not exist. Expected: {}", raw.display());
            return Texture::load(&out);
        };
        let key = format!("{TEX_VERSION}-{SKY_VERSION}-{st}");
        if self.fresh(&out, &key) {
            return Texture::load(&out);
        }
        std::fs::create_dir_all(out.parent().unwrap())?;
        let t = cook_sky(&raw)?;
        t.save(&out)?;
        self.done(&out, &key)?;
        Ok(t)
    }

    /// Einzelnes Bild ohne Stufen, das jedes Spiel braucht: blaues Rauschen und Schrift
    pub fn table(&self, name: &str, f: Format) -> Result<Texture> {
        let (raw, out) = (self.source(&format!("{name}.png")), self.cooked.join(format!("{name}.skt")));
        let key = stamp(&raw).map(|s| format!("{TEX_VERSION}-{s}"));
        let Some(key) = key.filter(|k| !self.fresh(&out, k)) else { return Texture::load(&out) };
        let mut t = cook_single(&raw, f)?;
        t.offsets.truncate(1);
        std::fs::create_dir_all(&self.cooked)?;
        t.save(&out)?;
        self.done(&out, &key)?;
        Ok(t)
    }

    pub fn set(&self, name: &str) -> Result<[Texture; 3]> {
        Ok(self.set_fit(name, u32::MAX)?.0)
    }
    /// Woraus ein Satz entsteht, wohin er kommt und die Kennung dazu. `None`: Es gibt ihn nur noch aufbereitet
    fn set_source(&self, name: &str) -> Result<(PathBuf, [PathBuf; 3], Option<String>)> {
        files::check_name(name)?;
        self.packs.allows(&format!("textures/{name}_base.png"))?;
        let (dir, outs) = self.set_files(name);
        let st: Vec<_> = ["base", "norm", "orm", "height", "mask", "alpha"]
            .iter()
            .filter_map(|k| stamp(&dir.join(format!("{name}_{k}.png"))))
            .collect();
        if st.is_empty() && !files::exists(&outs[0]) {
            if make::basic_set(&self.made.join("textures"), name)? {
                return self.set_source(name);
            }
            bail!("Texture set '{name}' does not exist. Expected: {}", dir.join(format!("{name}_base.png")).display());
        }
        Ok((dir, outs, (!st.is_empty()).then(|| format!("{TEX_VERSION}-{}", st.join("-")))))
    }
    /// Textursatz ohne die Stufen, die breiter als `top` Punkte sind, und die Kante des ganzen Bildes
    pub fn set_fit(&self, name: &str, top: u32) -> Result<([Texture; 3], u32)> {
        let (dir, outs, key) = self.set_source(name)?;
        let Some(key) = key.filter(|k| !(self.fresh(&outs[0], k) && outs[2].exists())) else { return fit(&outs, top) };
        self.whole(name, &dir, &outs, &key, None)?;
        fit(&outs, top)
    }
    fn whole(&self, name: &str, dir: &Path, outs: &[PathBuf; 3], key: &str, turn: Option<&Turn>) -> Result<()> {
        let t = Instant::now();
        let s = cook_set(dir, name)?;
        let _files = turn.map(|t| t.files.write().unwrap_or_else(PoisonError::into_inner));
        self.keep_set(outs, &s, key)?;
        log::info!("Texture {name}: {}×{}, {:.1} s", s[0].size[0], s[0].size[1], t.elapsed().as_secs_f32());
        Ok(())
    }
    fn keep_set(&self, outs: &[PathBuf; 3], s: &[Texture; 3], key: &str) -> Result<()> {
        std::fs::create_dir_all(outs[0].parent().unwrap())?;
        s.par_iter().zip(outs).try_for_each(|(s, o)| s.save(o))?;
        self.done(&outs[0], key)
    }
    /// Wie [`Self::set_fit`], aber ein Satz, der noch nicht aufbereitet ist, kommt beim ersten Mal nur mit den Stufen bis
    /// [`SOON`]. Das dauert einen Bruchteil und reicht für das erste Bild. Wer danach mehr verlangt, bekommt alles, und
    /// [`Self::unfinished`] nennt, was noch fehlt
    pub fn set_soon(&self, name: &str, top: u32) -> Result<([Texture; 3], u32)> {
        let (dir, outs, key) = self.set_source(name)?;
        let Some(key) = key.filter(|k| !self.fresh(&outs[0], k)) else { return self.set_fit(name, top) };
        let had = self.begun().contains_key(name);
        if had && top > SOON {
            self.finish_set(name)?;
            return self.set_fit(name, top);
        }
        let full = set_size(&dir, name)?;
        if full <= SOON {
            return self.set_fit(name, top);
        }
        let turn = self.begun().entry(name.into()).or_default().clone();
        // Mit dieser Kennung gilt für alle anderen der Satz als veraltet
        let part = format!("{key} up to {SOON}");
        if !(self.fresh(&outs[0], &part) && outs[2].exists()) && !self.fresh(&outs[0], &key) {
            let t = Instant::now();
            let s = cook_set_to(&dir, name, SOON)?;
            let _files = turn.files.write().unwrap_or_else(PoisonError::into_inner);
            self.keep_set(&outs, &s, &part)?;
            log::debug!("Texture {name}: up to {SOON} of {full}, {:.1} s", t.elapsed().as_secs_f32());
        }
        let _files = turn.files.read().unwrap_or_else(PoisonError::into_inner);
        Ok((fit(&outs, top.min(SOON))?.0, full))
    }
    fn begun(&self) -> MutexGuard<'_, BTreeMap<String, Arc<Turn>>> {
        self.begun.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// Sätze, von denen es erst die kleinen Stufen gibt
    pub fn unfinished(&self) -> Vec<String> {
        self.begun().keys().cloned().collect()
    }
    /// Den Rest eines solchen Satzes aufbereiten, damit der nächste Start alles vorfindet
    pub fn finish_set(&self, name: &str) -> Result<()> {
        let Some(turn) = self.begun().get(name).cloned() else { return Ok(()) };
        // Wer denselben Satz gerade will, wartet hier, statt ihn ein zweites Mal zu packen
        let _work = turn.work.lock().unwrap_or_else(PoisonError::into_inner);
        let done = self.set_source(name).and_then(|(dir, outs, key)| match key {
            Some(k) if !self.fresh(&outs[0], &k) => self.whole(name, &dir, &outs, &k, Some(&turn)),
            _ => Ok(()),
        });
        // Geht es schief, versucht es niemand in jedem Bild noch einmal
        self.begun().remove(name);
        done
    }
}
/// Farbe, Normale, ORM laden
fn fit(f: &[PathBuf; 3], top: u32) -> Result<([Texture; 3], u32)> {
    let (a, full) = Texture::fit(&f[0], top)?;
    Ok(([a, Texture::fit(&f[1], top)?.0, Texture::fit(&f[2], top)?.0], full))
}

#[cfg(test)]
mod tests {
    use crate::assets::Assets;
    use skald_asset::make::save_png;
    /// Das erste Bild bekommt nur kleine Stufen. Danach ist alles da, und wer alles will, bekommt nie nur einen Teil
    #[test]
    fn a_new_set_comes_small_first_and_whole_afterwards() {
        let cook = Assets::bare().cook;
        let dir = cook.game.join("textures");
        std::fs::create_dir_all(&dir).unwrap();
        let [w, h] = [1024u32, 64];
        for k in ["base", "height", "norm", "orm"] {
            let px: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 251) as u8).collect();
            save_png(&dir.join(format!("soon_{k}.png")), w, h, 3, &px).unwrap();
        }
        let edge = |t: &([skald_asset::Texture; 3], u32)| (t.0.each_ref().map(|t| t.size[0]), t.1);
        assert_eq!(edge(&cook.set_soon("soon", 2048).unwrap()), ([512; 3], 1024));
        assert_eq!(cook.unfinished(), ["soon"]);
        // Beim nächsten Start weiß davon niemand mehr, nur die Datei
        let next = Assets::bare().cook;
        assert_eq!(edge(&next.set_soon("soon", 256).unwrap()), ([256; 3], 1024));
        assert_eq!(next.unfinished(), ["soon"]);
        assert_eq!(edge(&next.set_soon("soon", 2048).unwrap()), ([1024; 3], 1024));
        assert!(next.unfinished().is_empty());
        // Der erste findet jetzt alles vor
        cook.finish_set("soon").unwrap();
        assert!(cook.unfinished().is_empty());
        assert_eq!(edge(&cook.set_fit("soon", 512).unwrap()), ([512; 3], 1024));
    }
}
