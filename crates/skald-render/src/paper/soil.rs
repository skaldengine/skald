use super::{
    Host,
    make::Hold,
    real_shaders,
    stage::{Stage, materials, paint},
    state::state,
    worn::until,
};
use crate::{AIR_WEATHER, Dressed, GroundLook, LandLook, LayerDesc, MaterialDesc, On, Plan, ShaderFile, Shows, Worn};
use anyhow::{Context, Result, ensure};
use skald_gpu::ShaderPaths;
use std::sync::Arc;

const NAMES: [&str; 3] = ["loam", "shale", "turf"];
const TEXT: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color.r = 1; }\n";
const WHOLE: &str = "own_land.slang";
const STEP: &str = "resolve_land_own";

fn worn(ground: &str) -> Worn {
    Worn { grounds: [ground.to_string()].into(), ..Default::default() }
}
fn set_out(paths: ShaderPaths, first: Option<Worn>) -> Result<Stage> {
    let mut s = Stage::real(Host::Strong, paths)?;
    s.r.worn = first;
    let on = On { land: true, ..On::NONE };
    let file = |n: &str| ShaderFile { name: n.into(), path: n.into(), label: n.into(), text: Some(TEXT.into()), on };
    s.r.ready_for(NAMES.map(file).into(), false, false)?;
    let own = |n: &str| MaterialDesc { shader: Some(n.into()), ground: true, ..paint([0.5; 3], 0.8) };
    let own = NAMES.map(|n| (n.to_string(), own(n)));
    let all: Vec<_> = materials().into_iter().filter(|m| m.1.decal.is_none()).chain(own).collect();
    s.r.res.set_materials(&all)?;
    s.scenery()?;
    lie(&mut s, "loam");
    Ok(s)
}
fn lie(s: &mut Stage, material: &str) {
    let ground = GroundLook { material: material.into(), sides: false, blend: 0.2, wet: 0.0 };
    s.view().land = Some(Arc::new(LandLook { grounds: vec![ground], ..Default::default() }));
}
fn dress(s: &mut Stage, ground: &str) -> Result<()> {
    let (shelf, paths) = s.r.wardrobe().context("the game has no shaders")?;
    s.r.wear(Dressed::new(shelf, worn(ground), &paths)?)
}
fn shown(s: &mut Stage) -> Result<&'static str> {
    s.frames(1)?;
    ensure!(s.does(STEP) == 1, "the ground lies there without its shader");
    let steps = s.r.passes.rays.as_ref().and_then(|r| r.geometry.land_own);
    let steps = steps.context("there are no steps for the ground of a land")?;
    Ok(s.r.pipelines.desc(steps.shown[0]).file)
}

#[test]
fn another_land_brings_its_own_program_and_the_large_one_draws_until_then() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn("loam")))?;
    s.r.gentle = true;
    let first = shown(&mut s)?;
    ensure!(first != WHOLE, "its own program is enough for the first picture");
    s.r.live = true;
    dress(&mut s, "shale")?;
    ensure!(!s.r.is_dressed(Shows::default(), false)?, "neither its own program nor the large one is made");
    ensure!(shown(&mut s)? == first, "the land before is still there");
    until(&mut s, "the program of the second land never came", |s| s.r.is_dressed(Shows::default(), false))?;
    lie(&mut s, "shale");
    ensure!(shown(&mut s)? != first);
    until(&mut s, "the large program was never prepared", |s| shown(s).map(|_| !s.r.pipelines.has_beside()))?;
    let second = shown(&mut s)?;
    ensure!(second != WHOLE && second != first, "{second}");
    dress(&mut s, "turf")?;
    ensure!(s.r.is_dressed(Shows::default(), false)?, "the large one is there");
    lie(&mut s, "turf");
    ensure!(shown(&mut s)? == WHOLE && s.r.pipelines.has_beside());
    until(&mut s, "the program of the third land never came", |s| Ok(shown(s)? != WHOLE))?;
    s.right()
}
#[test]
fn snow_on_a_land_has_its_own_program_and_no_picture_waits_for_it() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn("loam")))?;
    s.r.gentle = true;
    shown(&mut s)?;
    let white = |s: &Stage| s.does("resolve_land_own_snow");
    ensure!(white(&s) == 0, "no snow, no program for it");
    let before: Vec<_> = s.r.pipelines.late().collect();
    s.r.live = true;
    let long = Hold::all_but("snow");
    until(&mut s, "two long programs never began", |s| shown(s).map(|_| state().holds == 2))?;
    let snow = |s: &mut Stage, depth: f32| (s.view().air.gpu.on, s.view().air.gpu.snow_depth) = (AIR_WEATHER, depth);
    snow(&mut s, 0.2);
    shown(&mut s)?;
    ensure!(white(&s) == 0 && s.r.pipelines.has_beside(), "the ground stays as it is while the program is made");
    s.view().cut = true;
    shown(&mut s)?;
    ensure!(!s.r.pipelines.late().any(|n| n == "resolve_land_snow"), "a cut waits for what is already on its way");
    s.view().cut = false;
    until(&mut s, "the snow never came", |s| shown(s).map(|_| white(s) == 1))?;
    ensure!(state().holds == 2, "the snow came only when a long program was done");
    drop(long);
    let waited: Vec<_> = s.r.pipelines.late().filter(|n| !before.contains(n)).collect();
    ensure!(waited.is_empty(), "a picture waited for {waited:?}");
    snow(&mut s, 0.0);
    shown(&mut s)?;
    ensure!(white(&s) == 0, "the snow has melted");
    s.right()
}
#[test]
fn a_measured_picture_waits_for_the_program_of_its_land() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, None)?;
    ensure!(shown(&mut s)? == WHOLE, "nobody knows yet what the scene wears");
    dress(&mut s, "loam")?;
    ensure!(s.r.is_dressed(Shows::default(), true)?);
    let small = shown(&mut s)?;
    let m = s.r.making();
    ensure!(small != WHOLE && m.draws.contains(&format!("{small} [{STEP}]")), "{m:?}");
    ensure!(m.begun.is_empty() && m.in_line.is_empty() && !s.r.draws_with_more(), "{m:?}");
    s.right()
}
#[test]
fn a_land_with_a_plan_or_snow_is_ready_before_its_first_picture() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn("loam")))?;
    s.r.gentle = true;
    shown(&mut s)?;
    s.r.live = true;
    let before: Vec<_> = s.r.pipelines.late().collect();
    let land = Shows { land: true, ..Shows::default() };
    ensure!(s.r.is_dressed(land, false)?);
    for shows in [Shows { plan: true, ..land }, Shows { snow: true, ..land }] {
        ensure!(!s.r.is_dressed(shows, false)?, "its picture would wait: {shows:?}");
        until(&mut s, "the programs of the land never came", |s| s.r.is_dressed(shows, false))?;
    }
    s.view().plan = Some(Plan { per_m: 1.0, w: 2, h: 2, grid: Arc::new(vec![0; 4]), ..Default::default() });
    shown(&mut s)?;
    s.view().plan = None;
    (s.view().air.gpu.on, s.view().air.gpu.snow_depth, s.view().cut) = (AIR_WEATHER, 0.2, true);
    shown(&mut s)?;
    ensure!(s.does("resolve_land_own_snow") == 1, "it is white at once");
    let waited: Vec<_> = s.r.pipelines.late().filter(|n| !before.contains(n)).collect();
    ensure!(waited.is_empty(), "a picture waited for {waited:?}");
    s.right()
}
#[test]
fn a_ground_with_a_shader_and_no_picture_reads_white_and_not_the_first_picture_there_is() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn("loam")))?;
    let layer = |s: &Stage, n: &str| {
        let m = s.r.res.materials[s.r.res.material_ids[n] as usize].a;
        ([m.base, m.norm, m.orm], m.tint, m.rough)
    };
    let (white, ..) = layer(&s, "ground");
    let (ids, tint, rough) = layer(&s, "loam");
    ensure!(ids == white && ids.iter().all(|i| *i != 0), "{ids:?} instead of {white:?}");
    ensure!(tint[..3] == [0.5; 3] && rough == 0.8, "its own colour and roughness stay");
    let said_nothing = MaterialDesc { shader: Some("loam".into()), a: LayerDesc::default(), ..Default::default() };
    s.r.res.set_materials(&[("loam".to_string(), said_nothing)])?;
    ensure!(layer(&s, "loam").0 == white);
    Ok(())
}
