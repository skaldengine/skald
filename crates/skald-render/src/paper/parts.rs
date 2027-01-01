use super::stage::{Stage, materials};
use crate::StackDesc;
use anyhow::Result;
use skald_gpu::PartTime;

fn parts(s: &Stage) -> Vec<(String, &'static str, String)> {
    let all: Vec<PartTime> = s.r.gpu.parts.lock().clone();
    all.into_iter().map(|p| (p.pass, p.part, p.program)).collect()
}

#[test]
fn a_pass_is_taken_apart_only_on_request_and_does_the_same_work() -> Result<()> {
    let mut s = Stage::plain()?;
    s.frames(5)?;
    let work = s.does("resolve");
    assert!(parts(&s).is_empty() && work > 0);
    s.r.gpu.take_apart(true);
    s.frames(5)?;
    let all = parts(&s);
    let plain = |p: &(String, &str, String)| p.1 == "without a shader" && p.2.starts_with("geometry.slang [resolve");
    assert!(all.iter().any(plain) && all.iter().all(|p| p.0 == "materials"), "{all:?}");
    assert!(s.r.gpu.timings.lock().iter().all(|t| t.0 != "without a shader"), "the passes stay a list of passes");
    assert_eq!(s.does("resolve"), work);
    s.r.gpu.take_apart(false);
    s.frames(5)?;
    assert!(parts(&s).is_empty());
    Ok(())
}
#[test]
fn layers_lie_behind_the_materials_and_are_counted_with_the_one_they_cover() -> Result<()> {
    let mut s = Stage::plain()?;
    let mut all = materials();
    let stone = all[0].1.a.clone();
    all.iter_mut().filter(|m| m.0 == "stone").for_each(|m| {
        m.1.layers = vec![StackDesc { a: stone.clone(), ..Default::default() }; 2];
    });
    s.r.res.set_materials(&all)?;
    let (rows, named) = (s.r.res.materials.len(), s.r.res.every_named().len());
    assert_eq!((rows, named), (all.len() + 2, all.len()));
    assert!(s.r.res.material_ids.values().all(|i| (*i as usize) < named), "no thing wears a layer alone");
    s.r.counting = true;
    s.frames(1)?;
    assert!(s.r.counted().is_some());
    Ok(())
}
#[test]
fn a_picture_is_counted_only_on_request() -> Result<()> {
    let mut s = Stage::plain()?;
    s.frames(2)?;
    assert!(s.does("tally_") == 0 && s.r.counted().is_none());
    s.r.counting = true;
    s.frames(1)?;
    assert!(s.does("tally_") == 2 && s.r.counted().is_some());
    s.r.counting = false;
    s.frames(1)?;
    assert!(s.does("tally_") == 0 && s.r.counted().is_none());
    Ok(())
}
