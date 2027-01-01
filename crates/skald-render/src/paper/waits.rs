use super::{
    real_shaders,
    worn::{dress, is_whole, set_out, until, worn},
};
use crate::Shows;
use anyhow::{Result, ensure};

const LEAN: &str = "[resolve_own_bare]";

fn has(all: &[String], what: &str) -> bool {
    all.iter().any(|n| n.ends_with(what))
}

#[test]
fn what_the_picture_shows_is_made_before_what_only_a_lower_quality_needs() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn(&["bark"], true)), None)?;
    (s.r.gentle, s.r.live) = (true, true);
    s.frames(1)?;
    let m = s.r.making();
    ensure!(has(&m.begun, LEAN), "the first picture asks for it, so it is the first to be made: {m:?}");
    ensure!(m.later > 0, "a lower quality has its turn behind it: {m:?}");
    ensure!(has(&m.draws, "[resolve_own]") && !has(&m.draws, LEAN), "{m:?}");
    ensure!(s.r.draws_with_more());
    until(&mut s, "the smallest program never came", |s| s.frames(1).map(|()| !s.r.draws_with_more()))?;
    let m = s.r.making();
    ensure!(has(&m.draws, LEAN), "what is made draws in the same picture, not one later: {m:?}");
    ensure!(m.begun.is_empty() && m.in_line.is_empty(), "{m:?}");
    s.right()
}
#[test]
fn a_measured_picture_waits_for_the_programs_of_a_scene_that_is_known_late() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, None, None)?;
    s.frames(1)?;
    ensure!(is_whole(&s)? && s.does("resolve_own_bare") == 1, "nobody knows yet what the scene wears");
    dress(&mut s, &["bark"])?;
    ensure!(s.r.is_dressed(Shows::default(), true)?);
    s.frames(1)?;
    let m = s.r.making();
    ensure!(!is_whole(&s)?, "the program with everything is not the right one: {m:?}");
    ensure!(s.does("resolve_own_bare") == 1, "plain surfaces have the smallest one: {m:?}");
    ensure!(m.begun.is_empty() && m.in_line.is_empty() && !s.r.draws_with_more(), "{m:?}");
    s.right()
}
