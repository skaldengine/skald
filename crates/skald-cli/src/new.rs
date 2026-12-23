//! `skald new`: ein kleines, sofort spielbares Spiel einer Art. Was darin steht, kommt aus `skald-start`.
use crate::names::name_ok;
use anyhow::{Result, ensure};
use skald_start::KINDS;
use std::path::Path;

pub fn create(root: &Path, name: &str, kind: &str) -> Result<()> {
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    let kind = skald_start::kind(kind)?;
    let dir = root.join("games").join(name);
    println!("Creating {} ({}) …", dir.display(), kind.name);
    skald_start::create(&dir, name, kind)?;
    println!(
        "Done: {}\n\
         Next steps:\n\
         \x20 skald --game {name} play     play it\n\
         \x20 skald --game {name} dev      open it, every saved file appears at once\n\
         \x20 skald --game {name} check    check everything without a graphics card\n\
         \x20 skald --game {name} test     let a bot play it\n\
         \x20 games/{name}/scenes/{scene}.toml and scripts/{scene}.luau are the best places to start",
        kind.about,
        scene = kind.scene
    );
    Ok(())
}
/// Alle Arten, für `skald new --help` und ohne Namen
pub fn list() -> String {
    KINDS.iter().map(|k| format!("  {:12} {}\n", k.name, k.about)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::{anim::Rig, assets::Assets};

    /// Jede Art lässt sich anlegen und ihre Dateien lesen, und die Figur hat das Skelett, das die Engine will
    #[test]
    fn every_kind_can_be_created() {
        let root = std::env::temp_dir().join(format!("skald_kinds_{}", std::process::id()));
        // Die Schrift gehört zur Engine, nicht zum Spiel
        std::fs::create_dir_all(root.join("assets")).unwrap();
        let font = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/font.json");
        std::fs::copy(font, root.join("assets/font.json")).unwrap();
        for k in KINDS.iter() {
            create(&root, k.name, k.name).unwrap();
            Assets::open(&root, k.name).unwrap_or_else(|e| panic!("{}: {e:#}", k.name));
            let puppet = root.join("games").join(k.name).join("models/wanderer.skraw");
            if puppet.exists() {
                let m = skald_asset::RawMesh::load(&puppet).unwrap().cook(&[], &[]).unwrap();
                Rig::new(&m.info.bones).unwrap();
            }
        }
        assert!(create(&root, "empty", "empty").is_err());
        std::fs::remove_dir_all(root).ok();
    }
}
