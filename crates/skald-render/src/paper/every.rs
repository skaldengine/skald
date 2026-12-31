use super::{
    Host,
    burning::{cards, effects, frames_of_smoke, smoke},
    real_shaders,
    scenes::{fill, flat},
    shapes::face,
    ship::{comes_along, shipped},
    stage::{Stage, materials, paint},
    state::state,
};
use crate::{
    AIR_WEATHER, Art, Brush, EffectBatch, EffectKind, FireView, FlatView, Frill, G_SHADOW, G_SUN, Glare, GlimGpu,
    I_TERRAIN, LOOK_SHOCK, LayerGpu, Levels, MaterialDesc, PoolGpu, PoolView, Probe, Quality, Run, Sheet, SparkBurst,
    SparkKind, SparkView, SpriteGpu, UiItem, View, WaterDesc, WaterSet, WindGpu,
};
use anyhow::{Context, Result, ensure};
use bytemuck::Zeroable;
use glam::Vec3;
use skald_asset::{
    Format, volume,
    weave::{Thread, Weave},
};
use skald_gpu::{Menus, vk};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

const WAYS: [Menus; 4] = [Menus::Rich, Menus::Plain, Menus::Bare, Menus::Painted];

fn menu() -> Vec<UiItem> {
    let item = |kind: u32| UiItem {
        kind,
        rect: [10.0 + 70.0 * kind as f32, 10.0, 60.0, 20.0],
        uv: [0.0, 0.0, 1.0, 1.0],
        color: [1.0; 4],
        sheet: 1,
        ..Default::default()
    };
    (0..9).map(item).collect()
}
fn every_effect(v: &mut View) {
    let e = &mut v.effects;
    *e = effects();
    e.kinds = (0..=LOOK_SHOCK).map(|look| EffectKind { look, soft: 0.2, lit: 0.5, ..Zeroable::zeroed() }).collect();
    e.kinds.push(EffectKind { trail: 1.0, trail_width: 0.1, ..e.kinds[3] });
    let first = e.batches[0];
    e.batches = (0..e.kinds.len() as u32).map(|kind| EffectBatch { kind, ..first }).collect();
    let fire = |volume: &str, x| FireView {
        pos: Vec3::new(x, 0.0, 1.0),
        scale: 1.0,
        heat: 1.0,
        stretch: [1.0; 2],
        taper: 0.0,
        lean: [0.0; 2],
        tint: [1.0; 3],
        volume: volume.into(),
    };
    (v.volumes, v.fires) = (vec![smoke()], vec![fire("", 0.0), fire("smoke", 1.0)]);
}
fn every_thing(v: &mut View) {
    fill(v);
    every_effect(v);
    let lake = WaterDesc { pos: Vec3::new(0.0, 0.05, 4.0), size: [4.0, 4.0], ..Default::default() };
    let sea = WaterDesc { pos: Vec3::NEG_Y, size: [900.0; 2], sea: Some(Default::default()), ..Default::default() };
    let path = vec![[0.0, 4.0, -30.0, 3.0], [0.0, 4.0, -4.0, 3.0], [0.0, 0.0, -3.5, 3.0], [0.0, 0.0, 20.0, 3.0]];
    let river = WaterDesc { path, flow: 2.0, ..Default::default() };
    v.water = Arc::new(WaterSet::new(&[lake, sea, river]));
    let a = &mut v.air.gpu;
    (a.stars, a.snow, a.hail, a.sand, a.drip) = (1.0, 0.5, 0.5, 0.5, 0.5);
    v.cards = Some(Box::new(cards()));
    v.env.glare = Glare { dirt: 0.5, flares: 0.5, streak: 0.5, ..Default::default() };
    v.probe = Some(Probe { id: 1, foot: Vec3::ZERO, head: Vec3::Y * 1.8, radius: 0.4 });
    v.ui = menu();
    v.sheets = vec![Arc::new(Sheet::picture([4, 4], vec![255; 64]))];
}
pub(super) fn every_brush(out: [u32; 2]) -> Box<FlatView> {
    let white = || Levels { px: vec![255; 4 * 4 * 4], offsets: vec![0] };
    let art =
        Art { id: 1, name: "leaf".into(), size: [4; 2], color: white(), normal: Some(white()), glow: Some(white()) };
    let sprite = SpriteGpu { ax: [1.0, 0.0], ay: [0.0, 1.0], tint: [1.0; 4], glow_power: 1.0, ..Zeroable::zeroed() };
    let kind = SparkKind::new(&EffectKind::zeroed());
    let burst = SparkBurst::new(&EffectBatch { count: 4, life: [1.0; 2], size: [0.1; 2], ..Zeroable::zeroed() }, 0.1);
    let glim = |flags| GlimGpu { range: 5.0, color: [1.0; 3], air: 0.5, flags, ..Zeroable::zeroed() };
    let brushes = [Brush::Plain, Brush::Multiply, Brush::Pool(0), Brush::Air(0), Brush::Sparks, Brush::Plain];
    let mut w = flat(out);
    w.runs = brushes.map(|brush| Run { first: 0, count: 1, brush }).into();
    (w.art, w.sprites) = (vec![Arc::new(art)], vec![sprite; 2]);
    w.pools = vec![PoolView { gpu: PoolGpu { glow: 1.0, ..Zeroable::zeroed() }, heights: vec![0.0; 8] }];
    w.airs = vec![WindGpu { amount: 0.5, sheets: 2, size: 1.0, ..Zeroable::zeroed() }];
    w.sparks = SparkView { kinds: vec![kind], bursts: vec![burst], count: 4, layer: 0 };
    w.layers.push(LayerGpu { blur: 2.0, ripple: 0.5, haze: 0.5, ..w.layers[0] });
    w.glims = vec![glim(G_SHADOW), glim(G_SUN), glim(0)];
    (w.walls, w.solid) = (vec![[0.0, 0.0, 1.0, 1.0]; 3], vec![[0.0; 2], [1.0, 0.0], [0.0, 1.0]]);
    (w.look.bloom, w.look.heat, w.look.shock_count) = (0.5, 0.5, 1);
    Box::new(w)
}
#[cfg(feature = "editor")]
fn edited(v: &mut View) {
    use crate::{EditView, Grid, MARK_AGENT, Pick};
    v.edit = Some(EditView {
        marks: v.instances.iter().map(|i| (i.id, MARK_AGENT)).collect(),
        grid: Some(Grid { axis: 1, at: 0.0, cell: 1.0, strength: 1.0 }),
        pick: Some(Pick { tag: 1, from: [10.0; 2], to: [60.0; 2] }),
    });
}
#[cfg(not(feature = "editor"))]
fn edited(_: &mut View) {}

fn dressed(s: &mut Stage) -> Result<()> {
    let who = s.person("face", face("skin")?, Vec3::new(2.0, 1.0, 3.0))?;
    let cloth = Arc::new(Weave { threads: vec![Thread::default(); 8], ..Default::default() });
    let still = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    s.r.res.drape(who, &cloth, &[still], &[0])?;
    s.r.res.skinned[who as usize].face.as_mut().context("a face that cannot smile")?.look.morphs = vec![1.0];
    Ok(())
}
fn everywhere(mut s: Stage) -> Result<Stage> {
    s.r.res.volumes.insert("smoke".into(), frames_of_smoke());
    s.r.fire_tex = Some(frames_of_smoke());
    s.r.set_font(&volume([4, 4, 1], Format::R8, vec![255; 16]))?;
    let mirror = MaterialDesc { mirror_reach: 900.0, ..paint([0.8; 3], 0.02) };
    s.r.res.set_materials(&[materials(), vec![("mirror".into(), mirror)]].concat())?;
    s.scenery()?;
    s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
    s.put("mirror", Vec3::new(-1.0, 1.0, 4.0), Vec3::splat(0.4))?;
    s.figure("skin", Vec3::new(-1.0, 1.0, 2.0))?;
    s.figure("fur", Vec3::new(1.0, 1.0, 3.0))?;
    dressed(&mut s)?;
    s.view().instances[0].flags = I_TERRAIN;
    Ok(s)
}
pub(super) fn drawn(s: &mut Stage, count: usize) -> Result<()> {
    for _ in 0..count {
        for v in &mut s.views {
            (v.effects.nr, v.effects.now) = (v.effects.nr + 1, v.effects.now + 1.0 / 60.0);
        }
        s.frames(1)?;
    }
    Ok(())
}
fn plants(s: &mut Stage) -> Result<()> {
    s.meadow("stone", 0.5);
    s.wood()
}
fn night(s: &mut Stage) -> Result<()> {
    every_thing(s.view());
    let v = s.view();
    let sun = v.env.sun_strength;
    (v.env.sun_strength, v.lights, v.decals) = (0.0, vec![], Default::default());
    (v.air.shelter, v.air.gpu.on) = (false, v.air.gpu.on & !AIR_WEATHER);
    drawn(s, 2)?;
    s.view().env.sun_strength = sun;
    Ok(())
}
fn try_all(s: &mut Stage) -> Result<()> {
    every_thing(s.view());
    plants(s)?;
    for quality in ["low", "medium", "high"] {
        s.r.quality = Quality::preset(quality).context("no such quality")?;
        drawn(s, 7).context(quality)?;
    }
    let (pos, on) = (s.view().cam.pos, s.view().air.gpu.on);
    (s.view().cam.pos, s.view().env.snowfall) = (Vec3::NEG_Y * 0.5, 0.5);
    s.view().air.gpu.on &= !AIR_WEATHER;
    drawn(s, 2).context("under water, and snow without weather")?;
    (s.view().cam.pos, s.view().env.snowfall, s.view().air.gpu.on) = (pos, 0.0, on);
    edited(s.view());
    drawn(s, 2).context("in the editor")?;
    (s.r.look.gamma, s.r.look.motion_blur) = (1.2, 0.5);
    s.view().debug = 9;
    drawn(s, 2).context("with a last step of its own")?;
    s.view().debug = 0;
    (s.r.upscaling.name, s.r.upscaling.frames) = ("fsr".into(), 1);
    drawn(s, 3).context("with another upscaler and pictures in between")?;
    s.r.upscaling = Default::default();
    for f in Frill::EVERY {
        s.view().leave_out(&[f]);
        drawn(s, 2).with_context(|| format!("without {}", f.word()))?;
    }
    night(s).context("at night, without shadows and decals")?;
    every_thing(s.view());
    s.view().flat = Some(every_brush(s.out));
    for quality in ["low", "high"] {
        s.r.quality = Quality::preset(quality).context("no such quality")?;
        drawn(s, 3).with_context(|| format!("2D, {quality}"))?;
    }
    for f in [Frill::Glow, Frill::Light, Frill::Extras] {
        s.view().leave_out(&[f]);
        drawn(s, 2).with_context(|| format!("2D without {}", f.word()))?;
    }
    s.views.push(View { instances: s.views[0].instances.clone(), ..Default::default() });
    s.look(1, Vec3::new(5.0, 3.0, 5.0));
    s.parts = vec![[0.0, 0.0, 0.5, 1.0], [0.5, 0.0, 0.5, 1.0]];
    for v in &mut s.views {
        v.flat = Some(every_brush([320, 360]));
    }
    drawn(s, 2).context("2D on a split screen")?;
    for v in &mut s.views {
        v.flat = None;
        every_thing(v);
    }
    drawn(s, 3).context("a split screen")
}
pub(super) fn idle() -> [BTreeSet<String>; 2] {
    let s = state();
    let used = s.pipes.iter().filter(|p| s.used.contains(p.0)).map(|p| p.1.clone()).collect();
    [s.pipes.values().cloned().collect(), used]
}

#[test]
fn a_played_card_chooses_like_the_real_one() -> Result<()> {
    for (host, way, small) in [
        (Host::Plays("uhd"), Menus::Plain, true),
        (Host::Plays("hd620"), Menus::Plain, true),
        (Host::Plays("gtx1060"), Menus::Rich, false),
        (Host::Intel, Menus::Plain, false),
        (Host::Strong, Menus::Rich, false),
    ] {
        let s = Stage::on(host, None)?;
        let g = &s.r.gpu;
        assert!(g.is_paper(), "{host:?}");
        assert_eq!((g.menus(), g.limits.is_small()), (way, small), "{host:?}");
        assert_eq!(g.draws_with_rays(), host == Host::Strong, "{host:?}");
        assert_eq!(g.limits.eight, host != Host::Plays("gtx1060"), "{host:?}");
        assert_eq!(g.limits.places == 6159, host == Host::Plays("uhd"), "{host:?}");
    }
    Ok(())
}
#[test]
fn every_card_draws_everything_in_every_way() -> Result<()> {
    let played = ["uhd", "hd620", "gtx1060"].map(|card| (Host::Plays(card), None));
    let ways = WAYS.map(|way| (Host::Intel, Some(way)));
    let (mut made, mut used, mut wrong) = (BTreeSet::new(), BTreeSet::new(), vec![]);
    let shipped = shipped()?;
    for (host, way) in played.into_iter().chain(ways) {
        let mut s = everywhere(Stage::on(host, way)?)?;
        if let Err(e) = try_all(&mut s) {
            wrong.push(format!("{host:?} with menus {:?}, {e:#}", s.r.gpu.menus()));
        }
        comes_along(&s, shipped)?;
        let [new, old] = idle();
        made.extend(new);
        used.extend(old);
    }
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    let never: Vec<_> = made.difference(&used).collect();
    assert!(never.is_empty(), "made, but never tried here: {never:#?}");
    Ok(())
}
#[test]
fn every_number_leads_a_shader_to_a_picture() -> Result<()> {
    let Some(shaders) = real_shaders() else { return Ok(()) };
    let shipped = shipped()?;
    let mut wrong = vec![];
    for host in [Host::Plays("uhd"), Host::Strong] {
        let mut s = everywhere(Stage::real(host, shaders.clone())?)?;
        if let Err(e) = try_all(&mut s).and_then(|()| s.right()) {
            wrong.push(format!("{host:?}, {e:#}"));
        }
        comes_along(&s, shipped)?;
        assert_eq!(idle()[1].contains("lighting_mirror"), host == Host::Strong, "{host:?}");
        let s = state();
        let read: BTreeMap<_, _> = s.read.values().map(|r| (&r.name, r.count())).collect();
        let [all, lost] = read.values().fold([0; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
        println!("{host:?}: {} numbers at {all} places of {} shaders, {lost} not found", s.tried, read.len());
        assert!(s.tried > 1000 && lost * 50 < all, "{:#?}", read.iter().filter(|r| r.1[1] > 0).collect::<Vec<_>>());
    }
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}
#[test]
fn a_number_without_a_picture_is_noticed() -> Result<()> {
    let Some(shaders) = real_shaders() else { return Ok(()) };
    let mut s = Stage::real(Host::Plays("uhd"), shaders)?;
    s.wrong = None;
    s.scenery()?;
    s.frames(3)?;
    let shown = state().shown.clone();
    state().shown.retain(|(table, n), _| *table != 0 || *n == 0);
    let why = s.frames(1).expect_err("no picture is there").to_string();
    assert!(why.contains("nothing was ever put there"), "{why}");
    state().shown = shown;
    state().shown.values_mut().for_each(|s| s.1 = vk::ImageLayout::TRANSFER_DST_OPTIMAL);
    let why = s.frames(1).expect_err("every picture is written").to_string();
    assert!(why.contains("has to be copied to there"), "{why}");
    Ok(())
}
