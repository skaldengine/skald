//! Bilder aufbereiten: Textursätze der Materialien und Himmel.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Result, bail, ensure};
use rayon::prelude::*;
use skald_asset::{Format, SKY_VERSION, TEX_VERSION, Texture, cook_set, cook_single, cook_sky, make};
use std::{path::PathBuf, time::Instant};

impl Cooker {
    /// Himmel: Rohbild `skies/<name>.hdr` und aufbereitete Datei
    pub fn sky_files(&self, name: &str) -> (PathBuf, PathBuf) {
        let raw = self.source(&format!("skies/{name}.hdr"));
        let out = self.target(&raw).join(format!("{name}.sky.skt"));
        (raw, out)
    }
    pub fn sky(&self, name: &str) -> Result<Texture> {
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
    /// Textursatz ohne die Stufen, die breiter als `top` Punkte sind, und die Kante des ganzen Bildes
    pub fn set_fit(&self, name: &str, top: u32) -> Result<([Texture; 3], u32)> {
        let (dir, outs) = self.set_files(name);
        let st: Vec<_> = ["base", "norm", "orm", "height", "mask", "alpha"]
            .iter()
            .filter_map(|k| stamp(&dir.join(format!("{name}_{k}.png"))))
            .collect();
        if st.is_empty() && !files::exists(&outs[0]) {
            if make::basic_set(&self.made.join("textures"), name)? {
                return self.set_fit(name, top);
            }
            bail!("Texture set '{name}' does not exist. Expected: {}", dir.join(format!("{name}_base.png")).display());
        }
        let key = format!("{TEX_VERSION}-{}", st.join("-"));
        if st.is_empty() || (self.fresh(&outs[0], &key) && outs[2].exists()) {
            return fit(&outs, top);
        }
        let t = Instant::now();
        std::fs::create_dir_all(outs[0].parent().unwrap())?;
        let s = cook_set(&dir, name)?;
        s.par_iter().zip(&outs).try_for_each(|(s, o)| s.save(o))?;
        self.done(&outs[0], &key)?;
        log::info!("Texture {name}: {}×{}, {:.1} s", s[0].size[0], s[0].size[1], t.elapsed().as_secs_f32());
        fit(&outs, top)
    }
}
/// Farbe, Normale, ORM laden
fn fit(f: &[PathBuf; 3], top: u32) -> Result<([Texture; 3], u32)> {
    let (a, full) = Texture::fit(&f[0], top)?;
    Ok(([a, Texture::fit(&f[1], top)?.0, Texture::fit(&f[2], top)?.0], full))
}
