use super::{
    Host, real_shaders,
    stage::{Stage, materials},
    worn::steps,
};
use crate::{I_WIND, MaterialDesc, ShaderFile};
use anyhow::{Context, Result, ensure};
use glam::Vec3;

const TEXT: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color *= .5; }\n";
const LEAF: &str = r#""a": {"set": "moss", "uv": true}, "cutout": true"#;

fn looks(keys: &str, paints: bool) -> Result<Vec<(String, MaterialDesc)>> {
    let fern = serde_json::from_str(&format!("{{\"shader\": \"fern\", \"shader_paints\": {paints}, {keys}}}"))?;
    Ok(materials().into_iter().filter(|m| m.1.decal.is_none()).chain([("fern".into(), fern)]).collect())
}
fn stage(keys: &str, paints: bool) -> Result<Option<Stage>> {
    let Some(paths) = real_shaders() else { return Ok(None) };
    let mut s = Stage::real(Host::Strong, paths)?;
    let looks = looks(keys, paints)?;
    let [name, label] = ["fern", "fern"].map(String::from);
    let file = ShaderFile { name, path: "fern".into(), label, text: Some(TEXT.into()), on: Default::default() };
    s.r.ready_for(vec![file.worn(&looks)], false, false)?;
    s.r.res.set_materials(&looks)?;
    s.scenery()?;
    s.put("fern", Vec3::Y, Vec3::ONE)?;
    s.view().instances.last_mut().context("nothing was put there")?.flags |= I_WIND;
    Ok(Some(s))
}
fn why(s: &mut Stage) -> Result<[Vec<&'static str>; 2]> {
    s.frames(1)?;
    let all = s.r.larger(&s.views[0]);
    ensure!(all.len() < 2, "{all:?}");
    Ok(all.into_iter().next().map_or_else(Default::default, |l| [l.why, l.spared]))
}

#[test]
fn a_leaf_in_the_wind_takes_the_smallest_program_if_its_shader_paints_it() -> Result<()> {
    let Some(mut s) = stage(LEAF, true)? else { return Ok(()) };
    let all = why(&mut s)?.concat();
    ensure!(all.is_empty(), "{all:?}");
    ensure!(s.does("resolve_own_bare") == 1 && steps(&s)?.windy, "its program knows the wind");
    s.r.res.set_materials(&looks(LEAF, false)?)?;
    ensure!(why(&mut s)? == [["a.set", "cutout"]; 2], "the key is gone, the program still knows the wind");
    ensure!(s.does("resolve_own_bare") == 0);
    s.right()
}
#[test]
fn without_the_key_wind_and_edge_need_the_usual_program() -> Result<()> {
    let Some(mut s) = stage(LEAF, false)? else { return Ok(()) };
    ensure!(why(&mut s)? == [["a.set", "cutout", "wind"]; 2], "the key would do away with all of it");
    ensure!(s.does("resolve_own_bare") == 0 && !steps(&s)?.windy);
    let aged = format!("{LEAF}, \"wear\": 0.6");
    s.r.res.set_materials(&looks(&aged, false)?)?;
    let [all, spared] = why(&mut s)?;
    ensure!(
        all == ["a.set", "cutout", "wear", "wind"] && spared.is_empty(),
        "no hint that would be a mistake: {all:?}"
    );
    s.right()
}
