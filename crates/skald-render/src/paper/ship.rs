use super::stage::Stage;
use anyhow::{Result, ensure};
use std::{collections::BTreeSet, sync::OnceLock};

type Programs = BTreeSet<(&'static str, &'static str)>;

pub(super) fn shipped() -> Result<&'static Programs> {
    static ALL: OnceLock<Result<Programs, String>> = OnceLock::new();
    let list = || -> Result<Programs> {
        let mut s = Stage::new()?;
        s.r.enlist_all()?;
        Ok(s.r.pipelines.programs())
    };
    ALL.get_or_init(|| list().map_err(|e| format!("{e:#}"))).as_ref().map_err(anyhow::Error::msg)
}
pub(super) fn comes_along(s: &Stage, shipped: &Programs) -> Result<()> {
    let loaded = s.r.pipelines.programs().into_iter().filter(|(file, _)| !file.starts_with("own"));
    let missing: Vec<_> = loaded.filter(|p| !shipped.contains(p)).collect();
    ensure!(
        missing.is_empty(),
        "The engine loads these shaders, but skald shaders does not make them for the package: {missing:?}. Register \
         them when the renderer starts, or name them in FOR_GAMES in sides.rs"
    );
    Ok(())
}

#[test]
fn shaders_that_only_include_others_come_along() -> Result<()> {
    let all = shipped()?;
    for p in [
        ("glass.slang", "shade_glass"),
        ("geometry.slang", "resolve"),
        ("geometry.slang", "own_gather"),
        ("rt_sparse_clear.slang", "lighting_sparse_clear"),
        ("light_effects.slang", "fx_step"),
        ("raster_stars.slang", "stars_vs"),
        ("flat_paint.slang", "fs"),
        ("ui_bare.slang", "vs"),
    ] {
        assert!(all.contains(&p), "{p:?} is missing");
    }
    Ok(())
}
