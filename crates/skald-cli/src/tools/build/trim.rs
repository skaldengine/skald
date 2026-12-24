//! Texturen für das fertige Spiel verkleinern: Die feinsten Stufen sind drei Viertel jeder Datei. Fertiges bleibt im
//! Cache und wird am Inhalt wiedererkannt.
use anyhow::{Context, Result};
use skald_asset::{Texture, apart};
use skald_core::{
    assets::Edge,
    files::{Item, hash, list},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

/// Gehört diese Datei zu einem Material? Himmel, Lampenbilder und Schrift bleiben, wie sie sind
fn of_material(path: &str) -> bool {
    path.starts_with("cache/cooked/") && [".0.skt", ".1.skt", ".2.skt"].iter().any(|e| path.ends_with(e))
}
/// `to`: Ordner für die verkleinerten Dateien dieses Spiels. Was darin niemand mehr braucht, geht weg
pub fn trim(items: &mut [Item], to: &Path, top: Edge) -> Result<()> {
    let mut used = BTreeSet::new();
    if let Some(top) = top.0 {
        std::fs::create_dir_all(to).with_context(|| format!("The folder {} cannot be created", to.display()))?;
        let mut all: Vec<_> = items.iter_mut().filter(|i| of_material(&i.path)).collect();
        // Immer nur wenige zugleich im Speicher
        for c in all.chunks_mut(8) {
            let new = apart(&*c, |i| one(&i.from, to, top))?;
            for (i, n) in c.iter_mut().zip(new) {
                if let Some(n) = n {
                    used.insert(n.clone());
                    i.from = n;
                }
            }
        }
        println!("{} of {} textures cut to {top} pixels.", used.len(), all.len());
    }
    for f in list(to).into_iter().filter(|f| !used.contains(f)) {
        std::fs::remove_file(&f).with_context(|| format!("could not delete {}", f.display()))?;
    }
    Ok(())
}
/// Die kleinere Datei, `None`, wenn die Textur nicht größer ist
fn one(from: &Path, to: &Path, top: u32) -> Result<Option<PathBuf>> {
    let b = std::fs::read(from).with_context(|| format!("could not read {}", from.display()))?;
    let name = from.file_stem().unwrap_or_default().to_string_lossy();
    let out = to.join(format!("{name}-{top}-{}.skt", &hash(&b)[..16]));
    Ok((out.exists() || Texture::trim(from, &out, top)?).then_some(out))
}

#[test]
fn only_textures_of_materials() {
    let yes = ["cache/cooked/rock.0.skt", "cache/cooked/g/rock.2.skt"];
    let no = ["cache/cooked/font.skt", "cache/cooked/dusk.sky.skt", "cache/cooked/a.lamp.skt", "games/x/ui/a.0.skt"];
    assert!(yes.iter().all(|p| of_material(p)) && !no.iter().any(|p| of_material(p)));
}
