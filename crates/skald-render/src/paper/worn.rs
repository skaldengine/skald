use super::{
    Host, real_shaders,
    stage::{Stage, materials, paint},
    state::state,
};
use crate::{Dressed, MaterialDesc, On, Rare, ShaderFile, Shows, Worn, frame::OwnSteps, view::I_OWN};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_gpu::ShaderPaths;
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

const NAMES: [&str; 3] = ["bark", "curb", "moss"];
const TEXT: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color.r = 1; }\n";
pub(super) type Names = BTreeSet<&'static str>;
const PATIENCE: Duration = Duration::from_secs(300);

pub(super) fn worn(names: &[&str], alone: bool) -> Worn {
    Worn { shaders: names.iter().map(|n| n.to_string()).collect(), alone, ..Default::default() }
}
fn looks(wear: f32) -> Vec<(String, MaterialDesc)> {
    let plain = MaterialDesc { wear: Some(wear), ..paint([0.5; 3], 0.8) };
    let own = NAMES.map(|n| (n.to_string(), MaterialDesc { shader: Some(n.into()), ..plain.clone() }));
    materials().into_iter().filter(|m| m.1.decal.is_none()).chain(own).collect()
}
fn begun(first: Worn) -> Result<Option<(Stage, Names)>> {
    real_shaders().map(|paths| begun_on(paths, first, None)).transpose()
}
pub(super) fn set_out(paths: ShaderPaths, first: Option<Worn>, dies: Option<&'static str>) -> Result<Stage> {
    let mut s = Stage::real(Host::Strong, paths)?;
    state().dies = dies;
    s.r.worn = first;
    let on = On { things: true, ..On::NONE };
    let file = |n: &str| ShaderFile { name: n.into(), path: n.into(), label: n.into(), text: Some(TEXT.into()), on };
    s.r.ready_for(NAMES.map(file).into(), false, false)?;
    s.r.res.set_materials(&looks(0.0))?;
    s.scenery()?;
    s.put("bark", Vec3::Y, Vec3::ONE)?;
    Ok(s)
}
pub(super) fn begun_on(paths: ShaderPaths, first: Worn, dies: Option<&'static str>) -> Result<(Stage, Names)> {
    let mut s = set_out(paths, Some(first), dies)?;
    s.r.gentle = true;
    s.frames(1)?;
    s.r.live = true;
    let before: Names = s.r.pipelines.late().collect();
    ensure!(!before.iter().any(|n| n.starts_with("resolve_own")), "the program of the scene was not made at once");
    Ok((s, before))
}
pub(super) fn steps(s: &Stage) -> Result<OwnSteps> {
    s.r.passes.rays.as_ref().and_then(|r| r.geometry.own).context("there are no steps for shaders of the game")
}
fn shown(s: &Stage) -> Result<&'static str> {
    Ok(s.r.pipelines.desc(steps(s)?.shown[0]).file)
}
pub(super) fn is_whole(s: &Stage) -> Result<bool> {
    Ok(shown(s)? == "own_resolve.slang")
}
pub(super) fn dress(s: &mut Stage, names: &[&str]) -> Result<()> {
    let (shelf, paths) = s.r.wardrobe().context("the game has no shaders")?;
    s.r.wear(Dressed::new(shelf, worn(names, true), &paths)?)
}
pub(super) fn until(s: &mut Stage, what: &str, done: impl Fn(&mut Stage) -> Result<bool>) -> Result<()> {
    let begin = Instant::now();
    while !done(s)? {
        ensure!(begin.elapsed() < PATIENCE, "{what}, after {PATIENCE:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}
fn waited(s: &Stage, before: &Names) -> Vec<&'static str> {
    s.r.pipelines.late().filter(|n| !before.contains(n)).collect()
}

#[test]
fn a_late_material_is_drawn_plain_until_the_program_with_everything_is_made() -> Result<()> {
    let Some((mut s, before)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    let own = |s: &Stage| s.r.lists.table.iter().rev().take(2).map(|i| i.flags & I_OWN != 0).collect::<Vec<_>>();
    until(&mut s, "what a lower quality needs never came", |s| {
        s.frames(1)?;
        Ok(!s.r.pipelines.has_beside())
    })?;
    s.put("moss", Vec3::X * 3.0, Vec3::ONE)?;
    s.frames(1)?;
    ensure!(!is_whole(&s)? && s.r.pipelines.has_beside(), "one scene alone needs no second program before");
    ensure!(own(&s) == [false, true], "what it does not know has the surface of its material: {:?}", own(&s));
    until(&mut s, "the program with everything never came", |s| s.frames(1).and_then(|()| is_whole(s)))?;
    ensure!(own(&s) == [true, true]);
    s.view().instances.pop();
    s.frames(1)?;
    ensure!(!is_whole(&s)?, "the small program is enough again");
    ensure!(waited(&s, &before).is_empty(), "the picture waited for {:?}", waited(&s, &before));
    s.right()
}
#[test]
fn plain_surfaces_take_the_smallest_program_as_soon_as_it_is_made() -> Result<()> {
    let Some((mut s, before)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    let lean = |s: &mut Stage| s.frames(1).and_then(|()| Ok(steps(s)?.lean.is_some()));
    until(&mut s, "the smallest program never came", lean)?;
    ensure!(s.does("resolve_own_bare") == 1);
    s.r.res.set_materials(&looks(0.5))?;
    ensure!(!lean(&mut s)?, "a surface that ages needs more");
    ensure!(s.does("resolve_own_bare") == 0);
    ensure!(waited(&s, &before).is_empty(), "the picture waited for {:?}", waited(&s, &before));
    s.right()
}
#[test]
fn a_picture_that_nobody_plays_waits_for_the_right_program() -> Result<()> {
    let Some((mut s, _)) = begun(worn(&["bark"], false))? else { return Ok(()) };
    (s.r.live, s.r.gentle) = (false, false);
    s.put("moss", Vec3::X * 3.0, Vec3::ONE)?;
    s.frames(1)?;
    ensure!(is_whole(&s)?);
    s.right()
}
#[test]
fn another_scene_changes_the_program_without_a_wait_in_the_picture() -> Result<()> {
    let Some((mut s, before)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    let first = shown(&s)?;
    dress(&mut s, &["bark", "curb"])?;
    ensure!(!s.r.is_dressed(Shows::default(), false)?, "neither its own program nor the large one is made");
    s.frames(1)?;
    ensure!(shown(&s)? == first, "the one before knows the bark as well");
    until(&mut s, "the program of the second scene never came", |s| s.r.is_dressed(Shows::default(), false))?;
    s.frames(1)?;
    let second = shown(&s)?;
    ensure!(second != first && !is_whole(&s)?, "{second}");
    dress(&mut s, &["bark"])?;
    ensure!(s.r.is_dressed(Shows::default(), false)?, "the way back is made already");
    s.frames(1)?;
    ensure!(shown(&s)? == first);

    s.r.worn = Some(worn(&["bark"], false));
    until(&mut s, "nobody prepared the large program", |s| {
        s.frames(1)?;
        Ok(!s.r.pipelines.has_beside())
    })?;
    s.put("moss", Vec3::X * 3.0, Vec3::ONE)?;
    dress(&mut s, &["bark", "moss"])?;
    ensure!(s.r.is_dressed(Shows::default(), false)?, "the large one is there");
    s.frames(1)?;
    ensure!(is_whole(&s)? && s.r.pipelines.has_beside());
    until(&mut s, "the program of the third scene never came", |s| s.frames(1).and_then(|()| Ok(!is_whole(s)?)))?;
    ensure!(waited(&s, &before).is_empty(), "the picture waited for {:?}", waited(&s, &before));
    s.right()
}
#[test]
fn a_finished_game_takes_along_the_program_of_every_scene() -> Result<()> {
    let Some((mut s, _)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    let mut files = vec![];
    for names in [&["bark", "moss"][..], &["curb"], &["moss", "bark"], &NAMES] {
        s.r.enlist_worn(&worn(names, true))?;
        files.extend(s.r.pipelines.own().chosen.map(|c| c.file));
    }
    ensure!(files[0] == files[2] && files[0] != files[1], "{files:?}");
    let own = s.r.pipelines.own();
    ensure!(files.iter().chain(&["own_resolve.slang"]).all(|f| own.made.contains_key(*f)));
    ensure!(files.iter().all(|f| s.r.pipelines.knows(f)), "each is a program of its own");
    Ok(())
}
#[test]
fn a_scene_with_soft_contacts_waits_for_its_large_program_before_it_begins() -> Result<()> {
    let Some((mut s, before)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    ensure!(s.r.is_dressed(Shows::default(), false)?);
    let shows = Shows { contact: true, ..Shows::default() };
    ensure!(!s.r.is_dressed(shows, false)?, "its picture would wait for it");
    until(&mut s, "the large program of the scene never came", |s| s.r.is_dressed(shows, false))?;
    s.view().env.contact = Some(Default::default());
    s.frames(1)?;
    let late: Vec<_> = waited(&s, &before).into_iter().filter(|n| n.starts_with("resolve_own")).collect();
    ensure!(late.is_empty() && s.does("resolve_own_large") == 1, "the picture waited for {late:?}");
    s.right()
}
#[test]
fn the_programs_of_other_scenes_are_made_once_and_touch_nothing_that_runs() -> Result<()> {
    let Some((mut s, before)) = begun(worn(&["bark"], true))? else { return Ok(()) };
    let (first, own) = (shown(&s)?, s.r.pipelines.own().clone());
    let mut next = s.r.soon().context("there is nothing to prepare")?;
    let (curb, rich) = (worn(&["curb"], true), Rare { own_rich: true, ..Rare::default() });
    ensure!(next.warm(&curb, Rare::default())? == 2, "the usual one and the smallest");
    ensure!(next.warm(&curb, Rare::default())? == 0, "a second scene with the same shaders");
    ensure!(next.warm(&curb, rich)? == 1, "only the large one is new");
    ensure!(next.warm(&worn(&[], true), rich)? == 0, "no shader of the game is there");
    next.crew().end();
    ensure!(next.warm(&worn(&["moss"], true), rich).is_err(), "the game has gone on into a scene");
    ensure!(*s.r.pipelines.own() == own);
    s.frames(1)?;
    ensure!(shown(&s)? == first && waited(&s, &before).is_empty());
    s.right()
}
