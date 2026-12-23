//! `skald new`: ein kleines, sofort spielbares Spiel einer Art. Was darin steht, kommt aus `skald-start`.
use crate::place::NewGame;
use anyhow::Result;
use skald_start::KINDS;
use std::path::Path;

pub fn create(at: &Path, name: &str, kind: &str) -> Result<()> {
    let kind = skald_start::kind(kind)?;
    let new = NewGame::at(at, name)?;
    println!("Creating {} ({}) …", new.dir.display(), kind.name);
    skald_start::create(&new.dir, name, kind)?;
    if let Err(e) = new.extras() {
        std::fs::remove_dir_all(&new.dir).ok();
        return Err(e);
    }
    println!("Done: {}\n{}", kind.about, new.next_steps(&kind.scene));
    Ok(())
}
/// Alle Arten, für `skald new --help` und ohne Namen
pub fn list() -> String {
    KINDS.iter().map(|k| format!("  {:12} {}\n", k.name, k.about)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::{anim::Rig, assets::Assets, files::Workspace};

    /// Jede Art lässt sich anlegen und ihre Dateien lesen, und die Figur hat das Skelett, das die Engine will
    #[test]
    fn every_kind_can_be_created() {
        let at = std::env::temp_dir().join(format!("skald_kinds_{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        // Die Schrift gehört zur Engine, nicht zum Spiel
        let home = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        for k in KINDS.iter() {
            create(&at, k.name, k.name).unwrap();
            let dir = at.join(k.name);
            let (root, name) = Workspace::of(home, &dir);
            Assets::open(&root, &name).unwrap_or_else(|e| panic!("{}: {e:#}", k.name));
            assert!(dir.join("AGENTS.md").is_file());
            let puppet = dir.join("models/wanderer.skraw");
            if puppet.exists() {
                let m = skald_asset::RawMesh::load(&puppet).unwrap().cook(&[], &[]).unwrap();
                Rig::new(&m.info.bones).unwrap();
            }
        }
        assert!(create(&at, "empty", "empty").is_err());
        std::fs::remove_dir_all(at).ok();
    }
}
