use super::{
    Host, engine,
    every::{drawn, every_brush, idle},
    scenes::{fill, ribbon, stain},
    shapes::ball,
    stage::{Stage, materials},
    state::state,
};
use crate::{
    Brush, ComputeDesc, Decal, EffectBatch, EffectKind, Given, I_TERRAIN, LayerDesc, MaterialDesc, On, OwnKind,
    OwnLook, OwnShader, PictureDesc, PictureFormat, PictureSize, Quality, RibbonVert, Run, ScreenAt, ScreenView, Shade,
    ShaderFile, UiItem, View, WaterDesc, WaterSet,
};
use anyhow::{Context, Result, ensure};
use bytemuck::Zeroable;
use glam::{Mat4, Vec3};
use skald_gpu::ShaderPaths;
use std::sync::Arc;

#[cfg(test)]
mod tests;

const SET: &str = "slate";
const OWN_ITEM: u32 = 8;
const ALONE: &str = "resolve_own";

fn files(folder: &str) -> Result<Vec<ShaderFile>> {
    let all = skald_files::list(engine().engine(folder));
    let all = all.into_iter().filter(|p| p.extension().is_some_and(|e| e == "slang"));
    let file = |path: std::path::PathBuf| {
        let name = path.file_stem().context("a shader without a name")?.to_string_lossy().into_owned();
        Ok(ShaderFile { label: format!("{name}.slang"), name, path, text: None, on: On::ANY })
    };
    let all: Result<Vec<_>> = all.map(file).collect();
    all.and_then(|all| if all.is_empty() { anyhow::bail!("{folder} is empty") } else { Ok(all) })
}
fn values(s: &OwnShader) -> Shade {
    let images = s.values.iter().filter(|v| v.kind == OwnKind::Image);
    images.map(|v| (v.name.clone(), Given::Name(SET.into()))).collect()
}
fn look(s: &OwnShader) -> OwnLook {
    OwnLook { shader: s.name.clone(), values: values(s) }
}
fn named(all: &[OwnShader], kind: OwnKind) -> Vec<(String, &OwnShader)> {
    let every =
        all.iter().flat_map(|s| s.values.iter().filter(move |v| v.kind == kind).map(move |v| (v.name.clone(), s)));
    every.collect()
}
fn worn(all: &[OwnShader]) -> Vec<(String, MaterialDesc)> {
    let mut out = vec![];
    for s in all {
        let a = LayerDesc { set: SET.into(), ..Default::default() };
        let of = MaterialDesc { a, shader: Some(s.name.clone()), values: values(s), ..Default::default() };
        let flat = s.does.surface && !s.does.moves && !s.does.holes;
        if s.does.things() {
            let reach = if s.does.moves { 0.1 } else { 0.0 };
            out.push((format!("on {}", s.name), MaterialDesc { reach, ..of.clone() }));
        }
        if flat {
            out.push((format!("below {}", s.name), MaterialDesc { special: "terrain".into(), ..of.clone() }));
        }
        if flat && !s.does.plain {
            out.push((format!("over {}", s.name), MaterialDesc { veil: Some(Default::default()), ..of.clone() }));
        }
        if s.does.decal {
            out.push((format!("stuck {}", s.name), MaterialDesc { decal: Some(Default::default()), ..of }));
        }
    }
    out
}
fn steps(all: &[OwnShader]) -> Vec<ComputeDesc> {
    let cells: Vec<_> = all.iter().filter(|s| s.does.cell).collect();
    let mut out: Vec<ComputeDesc> = vec![];
    for (name, reader) in named(all, OwnKind::Grid) {
        let from = cells.iter().find(|s| s.name == reader.name).or(cells.first());
        let Some(s) = from.filter(|_| out.iter().all(|d| d.name != name)) else { continue };
        out.push(ComputeDesc { name, shader: s.name.clone(), size: vec![32, 32], ..Default::default() });
    }
    for s in cells.iter().filter(|s| s.does.speck) {
        let name = format!("specks_{}", out.len());
        out.push(ComputeDesc { name, shader: s.name.clone(), size: vec![64, 4], specks: 64, ..Default::default() });
    }
    out
}
fn screens(all: &[OwnShader]) -> Vec<ScreenView> {
    const FORMATS: [PictureFormat; 4] =
        [PictureFormat::Light, PictureFormat::Color, PictureFormat::Number, PictureFormat::Numbers];
    let new = |s: &OwnShader, name: String, at| {
        let limit = 0.0;
        ScreenView { name, look: look(s), strength: 1.0, at, picture: None, repeat: 1, limit }
    };
    let mut out: Vec<ScreenView> = vec![];
    for (k, (name, reader)) in named(all, OwnKind::Picture).into_iter().enumerate() {
        let from = all.iter().find(|s| s.does.draw && s.name == reader.name);
        let Some(s) = from.filter(|_| out.iter().all(|o| o.name != name)) else { continue };
        let picture = Some(PictureDesc { size: PictureSize::Part(0.5), format: FORMATS[k % 4] });
        let at = [ScreenAt::Before, ScreenAt::After][k % 2];
        out.push(ScreenView { picture, repeat: 2 + k as u32 / 2 % 2, ..new(s, name, at) });
    }
    let ways = [ScreenAt::After, ScreenAt::Before, ScreenAt::Solid];
    for (k, s) in all.iter().filter(|s| s.does.screen).enumerate() {
        let reads = s.values.iter().any(|v| v.kind == OwnKind::Picture);
        out.push(new(s, s.name.clone(), if reads { ScreenAt::After } else { ways[k % 3] }));
    }
    out.extend(all.iter().filter(|s| s.does.light).map(|s| new(s, s.name.clone(), ScreenAt::Light)));
    out
}
fn around(v: &mut View, all: &[OwnShader]) {
    let of = |f: fn(&OwnShader) -> bool| all.iter().filter(move |s| f(s)).collect::<Vec<_>>();
    let stuck = of(|s| s.does.decal);
    let decal = |s: &&OwnShader| Decal { material: format!("stuck {}", s.name).into(), ..stain() };
    v.decals = Arc::new(stuck.iter().map(decal).collect());
    let wet = |(k, s): (usize, &&OwnShader)| {
        let (pos, look) = (Vec3::new(k as f32 * 3.0 - 3.0, 0.05, 3.0), look(s));
        WaterDesc { pos, size: [3.0; 2], shader: look.shader, values: look.values, ..Default::default() }
    };
    v.water = Arc::new(WaterSet::new(&of(|s| s.does.water).iter().enumerate().map(wet).collect::<Vec<_>>()));
    let e = &mut v.effects;
    *e = super::burning::effects();
    let first: EffectBatch = e.batches[0];
    e.looks = of(|s| s.does.particle).into_iter().map(look).collect();
    let kinds = (1..=e.looks.len() as u32).map(|own| EffectKind { own, soft: 0.2, ..Zeroable::zeroed() });
    e.kinds.extend(kinds);
    e.batches = (0..e.kinds.len() as u32).map(|kind| EffectBatch { kind, ..first }).collect();
    v.bands = of(|s| s.does.ribbon).into_iter().map(look).collect();
    let corners = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 2.0, 0.0]].map(ribbon);
    let bands = (1..=v.bands.len() as u32).flat_map(|own| corners.map(|c| RibbonVert { own, ..c }));
    v.ribbons.extend(bands);
    v.ui_looks = of(|s| s.does.ui).into_iter().map(look).collect();
    let item = |own| UiItem { kind: OWN_ITEM, own, rect: [10.0, 40.0, 60.0, 20.0], color: [1.0; 4], ..v.ui[0] };
    let items: Vec<_> = (0..v.ui_looks.len() as u32).map(item).collect();
    v.ui.extend(items);
    v.compute = Arc::new(steps(all));
    v.screens = screens(all);
}
fn played(s: &mut Stage, files: Vec<ShaderFile>) -> Result<Vec<String>> {
    let names: Vec<_> = files.iter().map(|f| f.name.clone()).collect();
    s.r.ready_for(files, false, false)?;
    let shelf = s.r.res.own.shelf.clone();
    let all = &shelf.shaders;
    s.set(SET)?;
    let worn = worn(all);
    s.r.res.set_materials(&[materials(), worn.clone()].concat())?;
    s.scenery()?;
    for (k, (name, _)) in worn.iter().filter(|m| m.1.decal.is_none()).enumerate() {
        let at = Vec3::new((k % 8) as f32 * 1.5 - 5.0, 1.0, (k / 8) as f32 * -1.5);
        s.put(name, at, Vec3::splat(0.6))?;
        if name.starts_with("below") {
            s.view().instances.last_mut().context("nothing was put there")?.flags = I_TERRAIN;
        }
    }
    let man = all.iter().find(|s| s.does.moves && !s.does.holes).or(all.iter().find(|s| s.does.surface));
    if let Some(m) = man {
        s.person("dressed", ball(&format!("on {}", m.name), true)?, Vec3::new(1.0, 1.0, 3.0))?;
    }
    fill(s.view());
    around(s.view(), all);
    Ok(names)
}
fn moves(s: &mut Stage, count: usize) -> Result<()> {
    for _ in 0..count {
        state().offered = s.r.res.sets.values().flat_map(|s| s.ids).collect();
        for i in &mut s.views[0].instances {
            i.xform = Mat4::from_translation(Vec3::Y * 0.001) * i.xform;
        }
        drawn(s, 1)?;
    }
    Ok(())
}
fn plays(host: Host, folder: &str, shaders: ShaderPaths) -> Result<usize> {
    let mut s = Stage::real(host, shaders)?;
    let names = played(&mut s, files(folder)?)?;
    let faults = s.r.res.own.wrong.join("\n");
    ensure!(faults.is_empty(), "{faults}");
    for quality in ["low", "medium", "high"] {
        s.r.quality = Quality::preset(quality).context("no such quality")?;
        moves(&mut s, 4).with_context(|| format!("{host:?} plays {folder}, {quality}"))?;
    }
    let mut flat = every_brush(s.out);
    flat.effects = names.clone();
    flat.runs.extend((0..names.len() as u32).map(|i| Run { first: 0, count: 1, brush: Brush::Effect(i) }));
    s.view().flat = Some(flat);
    moves(&mut s, 3).with_context(|| format!("{host:?} plays {folder} in 2D"))?;
    s.right().with_context(|| format!("{host:?} plays {folder}"))?;
    let [made, used] = idle();
    let mine = |p: &&String| p.contains("own_") || p.contains("_own") && *p != ALONE;
    let never: Vec<_> = made.difference(&used).filter(mine).collect();
    ensure!(never.is_empty(), "{host:?} plays {folder}: made, but never tried here: {never:#?}");
    let state = state();
    println!("{host:?}, {folder}: {} numbers, {} times a game could choose", state.tried, state.given);
    Ok(state.given)
}
fn plays_alone(folder: &str, name: &str, shaders: ShaderPaths) -> Result<()> {
    let mut s = Stage::real(Host::Strong, shaders)?;
    let files = files(folder)?.into_iter().filter(|f| f.name == name).collect();
    s.r.ready_for(files, false, false)?;
    s.set(SET)?;
    let worn: Vec<_> = worn(&s.r.res.own.shelf.clone().shaders).into_iter().take(1).collect();
    s.r.res.set_materials(&[materials(), worn.clone()].concat())?;
    s.scenery()?;
    s.put(&worn.first().context("nothing wears it")?.0, Vec3::Y, Vec3::ONE)?;
    moves(&mut s, 3)?;
    s.right()?;
    ensure!(idle()[1].contains(ALONE), "{ALONE} was never tried");
    Ok(())
}
