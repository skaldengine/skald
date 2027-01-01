use super::{
    real_shaders,
    stage::{Stage, materials},
    worn::{set_out, worn},
};
use crate::{AIR_WEATHER, I_WIND, Larger, MaterialDesc, On, ShaderFile, Shelf};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec3};

const KEYS: [(&str, &[&str]); 20] = [
    (r#""vary": 0.1"#, &[]),
    (r#""a": {"set": ""}"#, &[]),
    (r#""a": {"set": "", "tint": [0.3, 0.3, 0.3], "depth": 0.03}, "contact": 0.5, "emissive": [1, 0, 0]"#, &[]),
    (r#""a": {"set": "moss"}"#, &["a.set"]),
    (r#""a": {"set": "moss", "depth": 0.03}"#, &["a.set", "a.depth"]),
    (r#""a": {"set": "moss", "depth": 0.03, "uv": true}"#, &["a.set"]),
    (r#""a": {"set": "", "relief": 0.02}"#, &["a.relief"]),
    (r#""shader_paints": true, "a": {"set": "moss", "depth": 0.03, "relief": 0.02}"#, &[]),
    (r#""shader_paints": true, "a": {"set": "moss", "uv": true}, "cutout": true"#, &[]),
    (r#""a": {"set": ""}, "b": {"set": "moss"}"#, &["b"]),
    (r#""a": {"set": ""}, "special": "gem""#, &["special"]),
    (r#""a": {"set": ""}, "special": "road""#, &["special"]),
    (r#""a": {"set": ""}, "layers": [{"a": {"set": "moss"}}]"#, &["layers"]),
    (r#""a": {"set": ""}, "fabric": {}"#, &["fabric"]),
    (r#""a": {"set": ""}, "cloth": true"#, &["cloth"]),
    (r#""a": {"set": ""}, "cutout": true"#, &["cutout"]),
    (r#""a": {"set": ""}, "wear": 0.6"#, &["wear"]),
    (r#""a": {"set": ""}, "folds": 0.6"#, &["folds"]),
    (r#""a": {"set": ""}, "moss": 0.6"#, &["moss"]),
    (r#""a": {"set": ""}, "pane": 0.6"#, &["pane"]),
];

fn bark(keys: &str) -> Result<MaterialDesc> {
    Ok(serde_json::from_str(&format!("{{\"shader\": \"bark\", {keys}}}"))?)
}
fn why(s: &Stage) -> Vec<&'static str> {
    let all: Vec<Larger> = s.r.larger(&s.views[0]);
    assert!(all.iter().all(|l| l.material == "bark" && l.shader == "bark") && all.len() < 2, "{all:?}");
    all.into_iter().flat_map(|l| l.why).collect()
}

#[test]
fn every_key_that_keeps_a_shader_from_the_smallest_program_is_named() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn(&["bark"], true)), None)?;
    for (keys, names) in KEYS {
        s.r.res.set_materials(&[("bark".into(), bark(keys)?)])?;
        ensure!(s.r.res.asks_for_more(0).as_deref() == Some(names), "{keys}: {:?}", s.r.res.asks_for_more(0));
        ensure!(s.r.res.is_smallest(0) == names.is_empty(), "{keys}: the step decides otherwise");
    }
    Ok(())
}
#[test]
fn a_road_takes_the_smallest_program_while_its_shader_reads_the_marks() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn(&["bark"], true)), None)?;
    let shelf = |reads: &str| {
        let text = format!("void surface(inout Surface s, Point p, Values v) {{ s.rough = {reads}; }}");
        let on = On { things: true, ..On::NONE };
        Shelf::load(&[ShaderFile {
            name: "bark".into(),
            path: "bark".into(),
            label: "bark".into(),
            text: Some(text.into()),
            on,
        }])
    };
    s.r.res.set_shaders(shelf("p.rubber"));
    let road = |b: &str| Ok::<_, anyhow::Error>([("bark".to_string(), bark(&format!(r#""special": "road"{b}"#))?)]);
    s.r.res.set_materials(&road("")?)?;
    let all: [(&str, &[&str]); 3] = [("p.rubber", &[]), ("1", &["special"]), ("p.dry", &[])];
    for (reads, names) in all {
        s.r.res.set_shaders(shelf(reads));
        ensure!(s.r.res.asks_for_more(0).as_deref() == Some(names), "{reads}: {:?}", s.r.res.asks_for_more(0));
        ensure!(s.r.res.is_smallest(0) == names.is_empty(), "{reads}: the step decides otherwise");
    }
    s.r.res.set_materials(&road(r#", "b": {"set": "moss"}"#)?)?;
    ensure!(s.r.res.asks_for_more(0).as_deref() == Some(&["b"][..]) && !s.r.res.is_smallest(0));
    Ok(())
}
#[test]
fn a_picture_names_only_what_it_shows_and_what_its_things_do() -> Result<()> {
    let Some(paths) = real_shaders() else { return Ok(()) };
    let mut s = set_out(paths, Some(worn(&["bark"], true)), None)?;
    s.frames(1)?;
    ensure!(why(&s).is_empty() && s.does("resolve_own_bare") == 1, "{:?}", why(&s));
    let last = s.view().instances.len() - 1;
    s.view().instances[last].flags |= I_WIND;
    ensure!(why(&s) == ["wind"], "{:?}", why(&s));
    s.view().instances[last].flags &= !I_WIND;
    (s.view().air.gpu.on, s.view().air.gpu.snow_line) = (AIR_WEATHER, 0.0);
    ensure!(why(&s) == ["snow"], "{:?}", why(&s));
    s.view().air.gpu.snow_line = 1000.0;
    ensure!(why(&s).is_empty(), "no snow falls so far down: {:?}", why(&s));
    let other = materials().into_iter().filter(|m| m.1.decal.is_none());
    let new = bark(r#""a": {"set": "moss"}, "wear": 0.6"#)?;
    s.r.res.set_materials(&other.chain([("bark".into(), new)]).collect::<Vec<_>>())?;
    ensure!(why(&s) == ["a.set", "wear"], "{:?}", why(&s));
    s.view().instances[last].xform = Mat4::from_translation(Vec3::Z * 60.0);
    ensure!(why(&s).is_empty(), "it stands behind the camera: {:?}", why(&s));
    s.right()
}
