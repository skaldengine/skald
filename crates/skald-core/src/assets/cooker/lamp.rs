//! Bilder und Lichtprofile für Lampen aus `lights/`.
use super::{Cooker, stamp};
use crate::{assets::Assets, files};
use anyhow::{Result, ensure};
use skald_asset::{Format, LAMP_VERSION, TEX_VERSION, Texture, cook_lamp};
use skald_render::Renderer;
use std::{collections::BTreeSet, path::PathBuf};

const END: &str = ".lamp.skt";

impl Cooker {
    /// Rohdatei `lights/<name>.png` oder `.ies` und die aufbereitete
    pub fn lamp_files(&self, name: &str) -> (PathBuf, PathBuf) {
        let find = |x: &str| self.source(&format!("lights/{name}.{x}"));
        let raw = Some(find("ies")).filter(|p| files::exists(p)).unwrap_or_else(|| find("png"));
        let out = self.target(&raw).join(format!("{name}{END}"));
        (raw, out)
    }
    pub fn lamp(&self, name: &str) -> Result<Texture> {
        let (raw, out) = self.lamp_files(name);
        let Some(st) = stamp(&raw) else {
            ensure!(files::exists(&out), "light picture '{name}' does not exist. Expected: {}", raw.display());
            return Texture::load(&out);
        };
        let key = format!("{TEX_VERSION}-{LAMP_VERSION}-{st}");
        if self.fresh(&out, &key) {
            return Texture::load(&out);
        }
        std::fs::create_dir_all(out.parent().unwrap())?;
        let t = cook_lamp(&raw)?;
        t.save(&out)?;
        self.done(&out, &key)?;
        Ok(t)
    }
}
impl Assets {
    /// Namen aller Bilder und Profile in `lights/`, im fertigen Spiel aller aufbereiteten
    pub fn lamp_pictures(&self) -> BTreeSet<String> {
        let raw = ["png", "ies"].iter().flat_map(|x| self.list("lights", x));
        // Neben den Rohdateien liegen im Cache auch die Bilder anderer Spiele
        let done = if self.cook.art.exists() { vec![] } else { files::list(&self.cook.cooked) }.into_iter();
        let done = done.filter_map(|p| Some(p.file_name()?.to_str()?.strip_suffix(END)?.to_string()));
        raw.chain(done).collect()
    }
    pub fn upload_lamp_pictures(&self, r: &mut Renderer) -> Result<()> {
        for n in self.lamp_pictures() {
            if !r.pictures.contains_key(&n) {
                let t = self.cook.lamp(&n)?;
                let id = r.res.texture(&format!("light {n}"), &t)?;
                r.pictures.insert(n, (id, t.format == Format::Rgba16f));
            }
        }
        Ok(())
    }
}
