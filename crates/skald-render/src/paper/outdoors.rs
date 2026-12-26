use super::{
    scenes::{fill, flat},
    stage::Stage,
};
use crate::{Brush, Frill, Quality, Run, WaterDesc, WaterSet};
use anyhow::Result;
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
#[test]
fn what_is_left_out_is_not_drawn() -> Result<()> {
    let mut s = Stage::weak()?;
    fill(s.view());
    s.view().air.gpu.stars = 1.0;
    let all = ["stars_fs", "fall_fs", "paint_fs", "dome_part"];
    s.frames(2)?;
    assert_eq!(all.map(|n| s.does(n) > 0), [true; 4]);
    for (k, f) in [Frill::Stars, Frill::Weather, Frill::Water, Frill::Clouds].into_iter().enumerate() {
        s.view().leave_out(&[f]);
        s.frames(2)?;
        assert_eq!(all.map(|n| s.does(n) == 0), [0, 1, 2, 3].map(|n| n <= k), "{f:?}");
    }
    s.wood()?;
    s.frames(2)?;
    s.view().leave_out(&[Frill::Plants]);
    s.frames(2)?;
    assert!(s.view().fields.is_empty());
    let run = |brush| Run { first: 0, count: 1, brush };
    let runs = vec![run(Brush::Plain), run(Brush::Sparks), run(Brush::Multiply), run(Brush::Pool(0))];
    s.view().flat = Some(Box::new(crate::FlatView { runs, ..flat(s.out) }));
    s.view().leave_out(&Frill::EVERY);
    let w = s.view().flat.as_ref().unwrap();
    assert_eq!((w.lit, w.bounce, w.runs.len()), (false, 0.0, 2));
    Ok(())
}
#[test]
fn distant_trees_become_pictures_without_mesh_shaders_and_rays() -> Result<()> {
    let mut s = Stage::weak()?;
    s.frames(2)?;
    assert_eq!(s.does("raster_far"), 0);
    s.wood()?;
    let mut taken = vec![];
    for _ in 0..6 {
        s.frames(1)?;
        taken.push(s.does("run 20x20x1 raster_far_shrink.slang:shrink_sheet"));
    }
    assert!(taken.contains(&16) && taken.iter().all(|n| n % 16 == 0), "a sheet is taken as a whole: {taken:?}");
    assert_eq!(taken.last(), Some(&0), "and then stays: {taken:?}");
    assert_eq!([s.does("raster_far_draw.slang:order_far"), s.does("raster_far.slang:shade_far")], [1, 1]);
    s.r.quality = Quality::preset("low").unwrap();
    s.frames(2)?;
    assert_eq!(s.does("raster_far_draw.slang:order_far"), 1, "only grass ends early");
    Ok(())
}
#[test]
fn a_wood_casts_shadows_that_are_drawn_once() -> Result<()> {
    let mut s = Stage::weak()?;
    s.r.live = true;
    s.wood()?;
    let card = "raster_wood.slang:wood_vs";
    s.frames(80)?;
    let mut drawn = vec![];
    for _ in 0..30 {
        s.frames(1)?;
        drawn.push(s.does(card));
    }
    assert_eq!(drawn.iter().sum::<usize>(), 0, "nothing has changed: {drawn:?}");
    s.wood()?;
    let mut maps = 0;
    for _ in 0..80 {
        s.frames(1)?;
        assert!(s.does(card) <= 1, "one map in a frame");
        maps += s.does(card);
    }
    assert!(maps > 0, "new trees cast shadows");
    Ok(())
}
