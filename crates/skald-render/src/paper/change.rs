use super::{scenes::flat, stage::Stage};
use anyhow::{Context, Result};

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
    let near = [s.r.upscaler().id() == "skald", s.r.grass_near() == 0.0, s.r.lamp_counts() == [0; 2]];
    assert_eq!((near, s.r.is_3d()), ([true; 3], false));
    s.view().flat = None;
    s.frames(2)?;
    s.r.is_3d().then_some(()).context("the 3D side was not started")
}
