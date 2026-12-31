use super::{
    Host, folder, real_shaders, shaders,
    stage::{Stage, materials},
    state::state,
    worn::{begun_on, is_whole, until, worn},
};
use crate::{GlassDesc, MaterialDesc};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_gpu::ShaderPaths;
use std::collections::BTreeSet;

fn room(name: &str, paths: ShaderPaths) -> ShaderPaths {
    let dir = folder().join(name);
    std::fs::remove_dir_all(&dir).ok();
    ShaderPaths { driver: dir.join("pipelines.bin"), ..paths }
}
fn slow(_still_there: &Stage) -> BTreeSet<String> {
    std::mem::take(&mut state().slow)
}
fn start(paths: &ShaderPaths, dies: Option<&'static str>, glazed: bool) -> Result<Stage> {
    let mut s = Stage::drawn_by(Host::Strong, None, paths.clone())?;
    s.scenery()?;
    state().dies = dies;
    let pane = MaterialDesc { glass: Some(GlassDesc { thin: 0.005, ..Default::default() }), ..Default::default() };
    let all: Vec<_> = materials().into_iter().chain([("pane".to_string(), pane)]).collect();
    s.r.res.set_materials(&all)?;
    if glazed {
        s.put("pane", Vec3::new(1.0, 1.0, 2.0), Vec3::splat(0.6))?;
    }
    s.frames(3)?;
    ensure!(state().dies.is_none(), "it was never made");
    Ok(s)
}

#[test]
fn the_program_of_a_scene_that_killed_the_driver_is_left_out_for_the_large_one() -> Result<()> {
    let Some(paths) = real_shaders().map(|p| room("dying-scene", p)) else { return Ok(()) };
    let first = begun_on(paths.clone(), worn(&["bark"], true), Some("resolve_own"))?.0;
    ensure!(!is_whole(&first)? && state().dies.is_none());
    drop(first);
    for _ in 0..2 {
        let mut s = begun_on(paths.clone(), worn(&["bark"], true), None)?.0;
        s.frames(3)?;
        ensure!(is_whole(&s)? && s.does("resolve_own") > 0, "the large one draws");
        ensure!(slow(&s).is_empty(), "nothing is made without optimization");
        s.right()?;
    }
    Ok(())
}
#[test]
fn plain_surfaces_keep_the_usual_program_when_the_smallest_one_killed_the_driver() -> Result<()> {
    let Some(paths) = real_shaders().map(|p| room("dying-bare", p)) else { return Ok(()) };
    let mut first = begun_on(paths.clone(), worn(&["bark"], true), Some("resolve_own_bare"))?.0;
    until(&mut first, "the smallest program never came", |s| s.frames(1).map(|()| state().dies.is_none()))?;
    drop(first);
    let mut next = begun_on(paths, worn(&["bark"], true), None)?.0;
    until(&mut next, "what a lower quality needs never came", |s| {
        s.frames(1)?;
        Ok(!s.r.pipelines.has_beside())
    })?;
    next.frames(1)?;
    ensure!(!is_whole(&next)? && next.does("resolve_own") > 0 && next.does("resolve_own_bare") == 0);
    ensure!(slow(&next).is_empty(), "nothing is made without optimization");
    next.right()
}
#[test]
fn small_programs_for_panes_that_killed_the_driver_are_left_out_for_the_large_one() -> Result<()> {
    let paths = room("dying-panes", shaders()?);
    let does = |s: &Stage| ["shade_panes", "shade_mirrors", "shade_glass"].map(|p| s.does(p));
    assert_eq!(does(&start(&paths, Some("shade_panes"), true)?)[..2], [1, 1]);
    let next = start(&paths, None, true)?;
    assert_eq!(does(&next), [0, 0, 1]);
    assert_eq!(slow(&next), BTreeSet::new());
    Ok(())
}
#[test]
fn a_program_nothing_can_stand_in_for_is_made_without_optimization_alone() -> Result<()> {
    let paths = room("dying-light", shaders()?);
    let stored = |ending: &str| paths.driver.with_extension(ending).exists();
    let draws = |s: &Stage| s.does("rt.slang:lighting");
    let first = start(&paths, Some("lighting"), false)?;
    assert!(slow(&first).is_empty() && stored("careful"));
    drop(first);
    let second = start(&paths, Some("lighting"), false)?;
    assert_eq!(slow(&second).into_iter().collect::<Vec<_>>(), ["rt.slang:lighting"]);
    assert_eq!(draws(&second), 1, "it is slower, but it draws");
    drop(second);
    let third = start(&paths, None, false)?;
    assert!(slow(&third).len() > 20, "twice is too much, everything is made carefully");
    assert_eq!(draws(&third), 1);
    Ok(())
}
