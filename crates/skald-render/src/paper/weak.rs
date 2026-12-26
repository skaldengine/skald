use super::{
    scenes::{ribbon, stain},
    stage::Stage,
};
use crate::{EffectBatch, EffectKind, EffectsView, LOOK_GLOW, Quality, WaterDesc, WaterSet};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use std::sync::Arc;

#[test]
fn a_meadow_without_mesh_shaders_and_rays() -> Result<()> {
    let mut s = Stage::weak()?;
    s.frames(3)?;
    assert_eq!(s.does("cull_seeds"), 0);
    s.meadow("stone", 0.5);
    s.frames(3)?;
    assert_eq!(s.does("run 2x1x1 raster_fields.slang:cull_seeds"), 1, "one group for each block of 64");
    s.view().cam.target = Vec3::new(0.0, 2.0, 50.0);
    s.frames(3)?;
    assert_eq!(s.does("cull_seeds"), 0, "nothing of it is in the picture");
    Ok(())
}
#[test]
fn water_without_mesh_shaders_and_rays_is_painted_only_where_it_is_seen() -> Result<()> {
    let mut s = Stage::weak()?;
    let lake = WaterDesc { pos: Vec3::new(0.0, 0.1, 1.0), size: [4.0, 4.0], ..Default::default() };
    s.view().water = Arc::new(WaterSet::new(&[lake]));
    s.frames(1)?;
    assert_eq!((s.does("wave_tile"), s.does("paint_fs")), (1, 1), "the waves are made once");
    s.frames(2)?;
    assert_eq!((s.does("wave_tile"), s.does("paint_fs")), (0, 1));
    s.view().cam.target = Vec3::new(0.0, 2.0, 50.0);
    s.frames(2)?;
    assert_eq!(s.does("raster_water.slang"), 0, "it lies behind the camera");
    Ok(())
}
#[test]
fn decals_without_rays_change_only_how_surfaces_are_shaded() -> Result<()> {
    let mut s = Stage::weak()?;
    s.frames(2)?;
    assert_eq!((s.does("shade_plain"), s.does("shade_marked")), (1, 0));
    s.view().decals = Arc::new(vec![stain()]);
    s.frames(2)?;
    assert_eq!((s.does("shade_plain"), s.does("shade_marked")), (0, 1));
    Ok(())
}
#[test]
fn effects_without_rays_are_drawn_as_long_as_they_live() -> Result<()> {
    let mut s = Stage::weak()?;
    let kind = EffectKind { look: LOOK_GLOW, ..Zeroable::zeroed() };
    let new = EffectBatch { count: 3, life: [1.0; 2], size: [0.1; 2], ..Zeroable::zeroed() };
    let made = EffectsView { kinds: vec![kind], batches: vec![new], nr: 1, until: 0.05, ..Default::default() };
    s.view().effects = made;
    s.view().ribbons = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 2.0, 0.0]].map(ribbon).into();
    s.frames(1)?;
    assert_eq!((s.does("fx_spawn"), s.does("fx_vs"), s.does("ribbons_vs")), (1, 1, 1));
    assert_eq!(s.does("fx_cast"), 0, "without smoke nothing shades itself");
    s.view().effects.now = 1.0;
    s.view().ribbons.clear();
    s.frames(1)?;
    assert_eq!((s.does("light_effects.slang"), s.does("ribbons_vs")), (0, 0));
    Ok(())
}
#[test]
fn the_lowest_quality_draws_no_grass_far_away() -> Result<()> {
    let mut s = Stage::weak()?;
    s.meadow("stone", 0.5);
    s.view().cam.target = Vec3::NEG_Z * 2.0;
    for (name, away, groups) in [("medium", 15.0, 1), ("low", 15.0, 0), ("low", 3.0, 1)] {
        s.r.quality = Quality::preset(name).unwrap();
        s.view().cam.pos = Vec3::new(0.0, 1.0, away);
        s.frames(3)?;
        assert_eq!(s.does("raster_fields.slang:cull_seeds"), groups, "{name}, {away} m away");
    }
    Ok(())
}
