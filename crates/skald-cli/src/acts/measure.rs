use anyhow::Result;
use skald_core::assets::{Assets, Folder};
use std::collections::BTreeMap;

pub fn measured(folder: &Folder, models: &[String]) -> Result<BTreeMap<String, [[f64; 3]; 2]>> {
    let a = Assets::open(&folder.root, &name_of(folder))?;
    let one = |name: &String| {
        let model = a.mesh(name).ok()?;
        Some((name.clone(), [model.info.min, model.info.max].map(|p| p.as_dvec3().to_array())))
    };
    Ok(models.iter().filter_map(one).collect())
}
fn name_of(folder: &Folder) -> String {
    let last = folder.game.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if folder.root.game(&last) == folder.game {
        return last;
    }
    let inside = folder.game.strip_prefix(folder.root.join("")).unwrap_or(&folder.game);
    format!("../{}", inside.display())
}
