use super::{
    shapes::split,
    stage::{Stage, materials, paint},
};
use crate::{MaterialDesc, On, ShaderFile, Shelf, Unpictured, frame::T_FAR};
use anyhow::{Result, ensure};

const TEXT: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.color *= .5; }\n";

fn stage() -> Result<Stage> {
    let mut s = Stage::plain()?;
    s.wood()?;
    s.meadow("stone", 0.5);
    s.frames(2)?;
    let name = || "sway".to_string();
    let on = On { things: true, ..On::NONE };
    let file = ShaderFile { name: name(), path: "sway".into(), label: name(), text: Some(TEXT.into()), on };
    s.r.res.set_shaders(Shelf::load(&[file]));
    let needles = MaterialDesc { shader: Some(name()), ..paint([0.1, 0.3, 0.1], 0.8) };
    let all: Vec<_> = materials().into_iter().chain([("needles".to_string(), needles)]).collect();
    s.r.res.set_materials(&all)?;
    Ok(s)
}

#[test]
fn a_tree_with_one_shader_of_the_game_is_named_because_it_stays_a_mesh() -> Result<()> {
    let mut s = stage()?;
    let named = |s: &Stage| s.r.unpictured(&s.views[0]);
    ensure!(named(&s).is_empty(), "the engine draws all of these: {:?}", named(&s));

    s.r.res.mesh("tree", split("tree", ["stone", "needles"], 2.0)?)?;
    s.r.res.commit()?;
    let tree = Unpictured { model: "tree".into(), looks: vec![("needles".into(), "sway".into())] };
    ensure!(named(&s) == [tree], "{:?}", named(&s));

    s.r.tests |= T_FAR;
    ensure!(named(&s).is_empty(), "nobody asked for pictures");
    s.r.tests = 0;
    s.r.res.mesh("stone", split("stone", ["stone", "needles"], 1.0)?)?;
    s.r.res.commit()?;
    ensure!(named(&s).len() == 1, "what is small never becomes a picture");
    s.view().fields.remove(0);
    ensure!(named(&s).is_empty());
    Ok(())
}
