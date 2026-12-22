//! Die Dateien, die ein fertiges Spiel braucht, in seinen Ordner legen.
use crate::tools::files;
use anyhow::{Context, Result};
use skald_core::{
    assets::{Assets, Needs},
    scene::SceneDesc,
};
use skald_render::Renderer;
use std::path::{Path, PathBuf};

pub struct Pack<'a> {
    /// Ordner des fertigen Spiels
    pub dist: &'a Path,
}
impl Pack<'_> {
    pub fn copy(&self, from: &Path, to: &str) -> Result<()> {
        let to = self.dist.join(to);
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(from, &to).with_context(|| format!("could not copy {}", from.display()))?;
        Ok(())
    }
    /// Unter demselben Namen in einen Ordner
    fn put(&self, from: &Path, dir: &str) -> Result<()> {
        self.copy(from, &format!("{dir}/{}", from.file_name().unwrap().to_string_lossy()))
    }
    /// Szenen, Skripte und Werte des Spiels
    pub fn texts(&self, game: &str, a: &Assets) -> Result<()> {
        for f in shipped(&a.game) {
            self.copy(&f, &format!("games/{game}/{}", f.strip_prefix(&a.game)?.to_string_lossy()))?;
        }
        Ok(())
    }
    /// Quelltexte und fertig übersetzte Shader
    pub fn shaders(&self, root: &Path, r: &Renderer) -> Result<()> {
        for f in std::fs::read_dir(root.join("shaders"))?.flatten() {
            self.put(&f.path(), "shaders")?;
        }
        for f in r.pipelines.files()? {
            self.put(&f, "cache/shaders")?;
        }
        Ok(())
    }
    /// Aufbereitete Modelle, Himmel und Texturen, nur was das Spiel wirklich benutzt
    pub fn art(&self, a: &Assets, r: &Renderer, need: &Needs) -> Result<()> {
        let ck = &a.cook;
        for m in &need.models {
            self.copy(&ck.mesh_files(m).1, &format!("cache/cooked/{m}.skm"))?;
        }
        for s in a.skies()? {
            self.copy(&ck.sky_files(&s).1, &format!("cache/cooked/{s}.sky.skt"))?;
        }
        for s in r.res.sets.keys() {
            for (i, f) in ck.set_files(s).1.iter().enumerate() {
                self.copy(f, &format!("cache/cooked/{s}.{i}.skt"))?;
            }
        }
        for f in ["font.skt", "blue.skt"] {
            self.copy(&ck.cooked.join(f), &format!("cache/cooked/{f}"))?;
        }
        Ok(())
    }
    /// Schrift, Feuer und Höhenkarten liegen unverändert bei
    pub fn sources(&self, a: &Assets) -> Result<()> {
        let own = a.list("scenes", "toml").into_iter().filter_map(|s| SceneDesc::load(a, &s).ok()?.height);
        let all = ["font.json", a.info.height.as_str(), "fire.vol"].map(String::from);
        for f in all.into_iter().chain(own) {
            let p = a.cook.source(&f);
            // Ohne Höhenkarte ist der Name leer und zeigt auf den Ordner
            if p.is_file() {
                self.copy(&p, &format!("cache/cooked/{f}"))?;
            }
        }
        Ok(())
    }
    /// Klänge aus dem Spiel zuletzt, sie gehen vor
    pub fn sounds(&self, a: &Assets) -> Result<()> {
        for d in [&a.cook.art, &a.cook.game] {
            for f in std::fs::read_dir(d.join("sounds")).into_iter().flatten().flatten() {
                self.put(&f.path(), "cache/cooked/sounds")?;
            }
        }
        Ok(())
    }
}

/// Texte, die das fertige Spiel braucht, samt Unterordnern: alles außer Testspielern und Vergleichsbildern.
fn shipped(game: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    ["toml", "luau"].iter().for_each(|x| files(game, x, &mut v));
    v.retain(|p| !["bots", "pictures", "pictures.toml"].iter().any(|n| p.starts_with(game.join(n))));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn ships_subfolders_but_no_bots() {
        let g = std::env::temp_dir().join("skald_shipped_test");
        std::fs::remove_dir_all(&g).ok();
        for f in [
            "game.toml",
            "pictures.toml",
            "scripts/a.luau",
            "scripts/ui/hud.luau",
            "dialoge/dorf/x.toml",
            "bots/b.luau",
            "pictures/p.png",
            "models/m.skraw",
        ] {
            std::fs::create_dir_all(g.join(f).parent().unwrap()).unwrap();
            std::fs::write(g.join(f), "").unwrap();
        }
        let have: BTreeSet<_> =
            shipped(&g).iter().map(|p| p.strip_prefix(&g).unwrap().to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(
            have,
            ["game.toml", "scripts/a.luau", "scripts/ui/hud.luau", "dialoge/dorf/x.toml"].map(String::from).into()
        );
    }
}
