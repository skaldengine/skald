//! Welche Texturen ein fertiges Spiel mitnimmt.
use super::{Assets, Load, Needs, needs::base_sets};
use crate::files::{self, Workspace};
use anyhow::Result;
use std::{collections::BTreeSet, path::Path};

impl Assets {
    /// Textursätze für `skald build`. Ein Spiel, das je Szene lädt, bekommt ohnehin nur zu sehen, was seine Szenen
    /// brauchen und in `preload` steht. Draußen bleibt also, was nur ein Material benutzt, das kein Modell trägt und
    /// das kein Text des Spiels nennt. Lädt es alles auf einmal, kommt alles mit: Ein Skript darf sich den Namen
    /// dann auch zusammensetzen.
    pub fn shipped_sets(&self, need: &Needs) -> Result<BTreeSet<String>> {
        if self.info.load != Load::Scene {
            return Ok(need.sets.clone());
        }
        let mats = self.materials()?;
        let mut used: BTreeSet<String> = self.land_materials()?.into_iter().map(|m| m.0).collect();
        for m in &need.models {
            used.extend(self.cook.mesh_info(m)?.materials);
        }
        let said = self.said();
        let mut sets = base_sets(&mats, self.is_flat_game());
        sets.extend(self.shader_sets(None)?);
        let shelf = self.shelf_for(&mats);
        for (n, m) in &mats {
            if used.contains(n) || said.iter().any(|t| t.contains(n.as_str())) {
                sets.extend(m.every_set(&shelf).cloned());
            }
        }
        for s in self.list("scenes", "toml") {
            sets.extend(self.needs_of(&s)?.sets);
        }
        Ok(sets)
    }
    /// Alle Texte des Spiels und seiner Pakete, außer denen, die Materialien nur beschreiben
    fn said(&self) -> Vec<String> {
        let dirs = std::iter::once(self.game.as_path()).chain(self.packs.dirs());
        dirs.flat_map(|d| files::walk(d).into_iter().filter(move |p| Workspace::is_source(d, p) && talks(d, p)))
            .filter_map(|p| files::read_to_string(p).ok())
            .collect()
    }
}
fn talks(dir: &Path, p: &Path) -> bool {
    let kind = p.extension().and_then(|x| x.to_str()).unwrap_or("");
    let paint = p.starts_with(dir.join("materials")) || p.ends_with("materials.toml");
    ["toml", "luau", "talk", "json", "slang"].contains(&kind) && !paint
}

#[test]
fn what_only_describes_materials_does_not_count() {
    let d = Path::new("games/x");
    let yes = ["scripts/a.luau", "scenes/a/b.toml", "materials_of_old.toml", "dialogue/a.talk"];
    assert!(yes.iter().all(|f| talks(d, &d.join(f))));
    assert!(
        ["materials.toml", "materials/cloth.toml", "packages/a/materials.toml", "a.glb"]
            .iter()
            .all(|f| !talks(d, &d.join(f)))
    );
}
