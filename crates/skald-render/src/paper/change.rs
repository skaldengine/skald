use super::{
    scenes::{flat, stain},
    stage::{Stage, materials, paint},
};
use crate::{Decal, I_UNSEEN, MaterialDesc, Wipe};
use anyhow::{Context, Result};
use glam::Vec3;
use std::sync::Arc;

fn snapped(s: &mut Stage) -> Result<bool> {
    s.frames(1)?;
    let early = s.r.snapped().is_some();
    s.frames(skald_gpu::FRAMES + 1)?;
    anyhow::ensure!(!early, "the card is not done yet");
    Ok(s.r.snapped().is_some())
}
#[test]
fn the_picture_of_a_saved_game_comes_from_the_side_that_draws_next() -> Result<()> {
    let mut s = Stage::plain()?;
    let menu = Box::new(flat(s.out));
    s.view().flat = Some(menu.clone());
    s.frames(2)?;
    assert!(!s.r.is_3d());
    s.view().flat = None;
    s.r.ready_3d()?;
    s.r.snap(false);
    assert!(snapped(&mut s)?, "the first picture in 3D");
    s.view().flat = Some(menu);
    s.r.snap(true);
    assert!(snapped(&mut s)?, "the first picture in 2D");
    assert_eq!(s.r.snapped().map(|p| p.len()), None);
    Ok(())
}
#[test]
fn a_renderer_in_2d_answers_questions_about_3d() -> Result<()> {
    let mut s = Stage::new()?;
    s.view().flat = Some(Box::new(flat(s.out)));
    s.frames(2)?;
    s.r.average();
    s.r.snap(false);
    let near = [s.r.upscaler().id() == "skald", s.r.grass_near() == 0.0, s.r.lamp_counts() == [0; 3]];
    assert_eq!((near, s.r.is_3d()), ([true; 3], false));
    s.view().flat = None;
    s.frames(2)?;
    s.r.is_3d().then_some(()).context("the 3D side was not started")
}
#[test]
fn a_wiper_on_glass_marks_nothing_else() -> Result<()> {
    let all: [(fn() -> Result<Stage>, &str); 2] = [(Stage::plain, "resolve_marked"), (Stage::weak, "shade_marked")];
    for (stage, marked) in all {
        let mut s = stage()?;
        s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
        let wipe = Some(Wipe { reach: [0.1, 0.6], swing: [0.0, 1.5], ..Default::default() });
        s.view().instances.last_mut().unwrap().decals = Some(Arc::new(vec![Decal { wipe, ..stain() }]));
        s.frames(3)?;
        assert_eq!(s.does(marked), 0, "{marked}: only glass reads what a wiper does");
        s.view().instances[0].decals = Some(Arc::new(vec![stain()]));
        s.frames(3)?;
        assert!(s.does(marked) > 0, "{marked}");
    }
    Ok(())
}
#[test]
fn hidden_glass_is_not_even_looked_for() -> Result<()> {
    let mut s = Stage::plain()?;
    s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
    s.frames(3)?;
    let steps = |s: &Stage| ["glass.slang:find", "glass.slang:tint"].map(|w| s.does(w));
    let [find, tint] = steps(&s);
    assert!(find > 0);
    s.view().instances.last_mut().unwrap().flags |= I_UNSEEN;
    s.frames(2)?;
    assert_eq!(steps(&s), [0, tint], "it goes on throwing its coloured shadow");
    s.view().instances.pop();
    s.frames(2)?;
    assert_eq!(s.does("glass.slang"), 0);
    Ok(())
}
#[test]
fn tar_over_cracks_is_computed_only_where_a_picture_shows_a_road() -> Result<()> {
    assert!(materials().iter().any(|m| m.1.decal.is_some()), "decals in the game, none in the first pictures");
    let mut s = Stage::plain()?;
    let tar = paint([0.1; 3], 0.9);
    let road = MaterialDesc { special: "road".into(), b: Some(tar.a.clone()), ..tar };
    assert!(road.may_be_fine(), "a road has tar over its cracks unless it says otherwise");
    let all: Vec<_> = materials().into_iter().chain([("road".into(), road)]).collect();
    s.r.res.set_materials(&all)?;
    s.frames(3)?;
    let steps = |s: &Stage| ["geometry.slang:resolve", "resolve_fine", "resolve_marked"].map(|w| s.does(w));
    assert_eq!(steps(&s), [1, 0, 0], "a road that is only in the game costs nothing");
    s.put("road", Vec3::new(0.0, 0.0, 2.0), Vec3::new(4.0, 0.1, 4.0))?;
    s.frames(3)?;
    assert_eq!(steps(&s), [1, 1, 0], "the finer step takes the place of the plain one, the first number counts all");
    s.view().instances[0].decals = Some(Arc::new(vec![stain()]));
    s.frames(3)?;
    assert_eq!(steps(&s), [1, 0, 1], "the step for decals knows tar as well");
    Ok(())
}
#[test]
fn a_mirror_that_sees_far_is_computed_only_where_a_picture_shows_one() -> Result<()> {
    let mut s = Stage::plain()?;
    let mirror = MaterialDesc { mirror_reach: 900.0, ..paint([0.8; 3], 0.02) };
    let all: Vec<_> = materials().into_iter().chain([("mirror".into(), mirror)]).collect();
    s.r.res.set_materials(&all)?;
    s.frames(3)?;
    let steps = |s: &Stage| ["rt_mirror.slang:lighting_mirror", "rt.slang:lighting"].map(|w| s.does(w));
    assert_eq!(steps(&s), [0, 1], "a mirror that is only in the game costs nothing");
    s.put("mirror", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.4))?;
    s.frames(3)?;
    assert_eq!(steps(&s), [1, 1], "the ordinary light stays as it is");
    Ok(())
}
