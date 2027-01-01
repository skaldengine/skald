use super::{
    real_shaders,
    scenes::stain,
    stage::{Stage, materials, paint},
    worn::{set_out, worn},
};
use crate::{MaterialDesc, StackDesc};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_gpu::PartTime;
use std::sync::Arc;

pub(super) fn ran(s: &mut Stage) -> Result<Vec<PartTime>> {
    s.r.gpu.take_apart(true);
    s.frames(5)?;
    let all = s.r.gpu.parts.lock().clone();
    s.r.gpu.take_apart(false);
    ensure!(!all.is_empty(), "no pass came apart");
    Ok(all)
}
pub(super) fn why(s: &mut Stage, saving: &str) -> Result<String> {
    let all = ran(s)?;
    Ok(s.r.idle(saving, &s.views[0], &all).unwrap_or_else(|| "it runs".into()))
}
fn mossy() -> Result<Stage> {
    let mut s = Stage::plain()?;
    let wall = paint([0.5; 3], 0.8);
    let layers = vec![StackDesc { a: wall.a.clone(), far: 25.0, ..Default::default() }];
    let all = materials().into_iter().chain([("mossy".into(), MaterialDesc { layers, ..wall })]);
    s.r.res.set_materials(&all.collect::<Vec<_>>())?;
    Ok(s)
}

#[test]
fn a_shortcut_whose_program_did_not_run_says_why() -> Result<()> {
    let mut s = mossy()?;
    ensure!(why(&mut s, "materials_own")?.contains("a shader of the game"));
    ensure!(why(&mut s, "materials_slim")?.starts_with("no layer in the picture ends"));
    s.put("mossy", Vec3::new(0.0, 1.0, 2.0), Vec3::ONE)?;
    ensure!(why(&mut s, "materials_slim")? == "it runs");
    s.view().instances[0].decals = Some(Arc::new(vec![stain()]));
    let said = why(&mut s, "materials_slim")?;
    ensure!(said.starts_with("a decal anywhere") && !said.contains("contact"), "{said}");
    s.view().env.contact = Some(Default::default());
    let said = why(&mut s, "materials_slim")?;
    ensure!(said.starts_with("a decal anywhere") && said.contains(", and [env.contact]"), "{said}");
    ensure!(s.r.idle("materials_dry", &s.views[0], &[]).is_none(), "no program of its own, nothing to say");
    Ok(())
}
#[test]
fn a_program_that_is_missing_without_a_reason_is_still_named() -> Result<()> {
    let mut s = mossy()?;
    s.put("mossy", Vec3::new(0.0, 1.0, 2.0), Vec3::ONE)?;
    let mut all = ran(&mut s)?;
    ensure!(s.r.idle("materials_slim", &s.views[0], &all).is_none());
    all.retain(|p| !p.program.contains("resolve_fine"));
    let said = s.r.idle("materials_slim", &s.views[0], &all).unwrap_or_default();
    ensure!(said.contains("nothing known explains it"), "{said}");
    Ok(())
}
#[test]
fn a_shader_in_the_picture_takes_its_shortcut() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn(&["bark"], true)), None)?;
    ensure!(why(&mut s, "materials_own")? == "it runs");
    s.right()
}
