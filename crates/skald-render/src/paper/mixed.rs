use super::{
    Host, real_shaders,
    shapes::halves,
    stage::{Stage, materials, paint},
    worn::{steps, until},
};
use crate::{MaterialDesc, On, ShaderFile, Shows, frame::MATERIALS_OWN};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use std::{collections::BTreeMap, sync::Arc};

const STILL: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color.r = 1; }\n";
const MOVES: &str = "#pragma rays plain\nfloat3 move(Point p, Values v) { return float3(0, .05, 0); }\n";
const LARGE: &str = "resolve_own_large";

fn looks() -> Vec<(String, MaterialDesc)> {
    let plain = paint([0.5; 3], 0.8);
    let own = |name: &str, reach| MaterialDesc { shader: Some(name.into()), reach, ..plain.clone() };
    let lacquer = MaterialDesc { paint: Some(Default::default()), ..plain.clone() };
    let more = [("plate", own("plate", 0.0)), ("tyre", own("tyre", 0.1)), ("lacquer", lacquer)];
    let solid = materials().into_iter().filter(|m| m.1.decal.is_none());
    solid.chain(more.map(|(n, d)| (n.into(), d))).collect()
}
fn stage() -> Result<Option<Stage>> {
    let Some(paths) = real_shaders() else { return Ok(None) };
    let mut s = Stage::real(Host::Strong, paths)?;
    let on = On { things: true, ..On::NONE };
    let file = |(n, text): (&str, &str)| ShaderFile {
        name: n.into(),
        path: n.into(),
        label: n.into(),
        text: Some(text.into()),
        on,
    };
    s.r.ready_for([("plate", STILL), ("tyre", MOVES)].map(file).into(), false, false)?;
    s.r.res.set_materials(&looks())?;
    s.scenery()?;
    Ok(Some(s))
}
fn put(s: &mut Stage, name: &str, both: [&str; 2]) -> Result<()> {
    if !s.r.res.mesh_ids.contains_key(name) {
        s.r.res.mesh(name, halves(name, both)?)?;
    }
    s.put(name, Vec3::Y, Vec3::ONE)
}
fn large(s: &mut Stage) -> Result<usize> {
    s.frames(1)?;
    Ok(s.does(LARGE))
}

#[test]
fn paint_beside_a_shader_that_moves_points_keeps_its_clear_coat() -> Result<()> {
    let Some(mut s) = stage()? else { return Ok(()) };
    put(&mut s, "bumper", ["plate", "lacquer"])?;
    put(&mut s, "rubber", ["tyre", "stone"])?;
    ensure!(large(&mut s)? == 0, "nothing here needs the large step for shaders");
    let whole = steps(&s)?.set.whole.pair[1];
    ensure!(!s.r.pipelines.made(whole) && s.r.is_dressed(Shows::default(), false)?, "so nobody makes a program for it");

    (s.r.gentle, s.r.live) = (true, true);
    s.frames(1)?;
    let before: Vec<_> = s.r.pipelines.late().collect();
    put(&mut s, "wheel", ["tyre", "lacquer"])?;
    ensure!(
        !s.r.is_dressed(Shows::default(), false)?,
        "a scene with such a model waits for the program before it begins"
    );
    until(&mut s, "paint beside a moving shader never came", |s| Ok(large(s)? == 1))?;
    ensure!(s.r.is_dressed(Shows::default(), false)? && !s.r.draws_with_more());
    let late: Vec<_> = s.r.pipelines.late().filter(|n| !before.contains(n)).collect();
    ensure!(late.is_empty(), "the picture waited for {late:?}");

    s.view().instances.pop();
    ensure!(large(&mut s)? == 0, "without it nobody pays for the step");

    let rubber = s.view().instances.last_mut().context("nothing was put there")?;
    rubber.paint = Some(Arc::new(BTreeMap::from([("stone".into(), "lacquer".into())])));
    ensure!(large(&mut s)? == 1, "a script can paint it");
    s.view().instances.pop();
    ensure!(large(&mut s)? == 0);
    s.meadow("wheel", 1.0);
    ensure!(large(&mut s)? == 1, "copies of a field have the same parts");
    s.view().fields.clear();
    ensure!(large(&mut s)? == 0);

    s.r.tests |= MATERIALS_OWN;
    ensure!(large(&mut s)? == 1, "without the shortcut the bumper takes the step of its plate as a whole");
    s.right()
}
