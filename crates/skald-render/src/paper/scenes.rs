use super::{stage::Stage, state::state};
use crate::{
    AIR_CLOUDS, AIR_SKY, AIR_WEATHER, AirGpu, AirView, Art, Decal, FOREVER, Fit, FlatLook, FlatView, I_TERRAIN, Lamp,
    LayerGpu, Levels, MistGpu, Quality, RibbonVert, SparkView, Stamp, Tread, UiItem, View, WaterDesc, WaterSet,
};
use anyhow::{Context, Result};
use bytemuck::Zeroable;
use glam::{Mat4, Vec3};
use skald_gpu::{Extra, Menus};
use std::sync::Arc;

fn stain() -> Decal {
    Decal {
        material: "stain".into(),
        at: Mat4::from_translation(Vec3::new(0.0, 0.0, 2.0)),
        cell: 0,
        alpha: 1.0,
        tint: [1.0; 3],
        glow: 0.0,
        born: 0.0,
        ends: FOREVER,
        fade_in: 0.0,
        fade: 0.0,
        seed: 0.5,
        wipe: None,
    }
}
fn mist() -> MistGpu {
    MistGpu {
        pos: [0.0, 1.0, -2.0],
        density: 0.2,
        x: [0.3, 0.0, 0.0],
        rise: 0.1,
        y: [0.0, 0.5, 0.0],
        kind: 0,
        z: [0.0, 0.0, 0.3],
        soft: 0.5,
        color: [1.0; 3],
        clumps: 0.5,
        dust: 0.0,
        pad: [0; 3],
    }
}
fn weather() -> AirView {
    let gpu = AirGpu {
        on: AIR_SKY | AIR_CLOUDS | AIR_WEATHER,
        sun_dir: [0.0, 1.0, 0.0],
        sun_light: [1.0; 3],
        key_light: [1.0; 3],
        key_y: 1.0,
        cloud_a: [0.5; 4],
        cloud_b: [0.5; 4],
        cloud_low: 1000.0,
        cloud_high: 2000.0,
        rain: 0.6,
        rain_speed: 8.0,
        wet: 0.5,
        ..Default::default()
    };
    AirView { gpu, shelter: true, soil: None }
}
fn fill(v: &mut View) {
    let lamp = |id: u64, x: f32| Lamp { id, pos: Vec3::new(x, 3.0, 1.0), visible: true, ..Default::default() };
    let water = WaterDesc { pos: Vec3::new(0.0, 0.05, 4.0), size: [4.0, 4.0], ..Default::default() };
    v.air = weather();
    v.env.contact = Some(Default::default());
    v.env.dust = 0.5;
    v.cam.aperture = 0.5;
    v.lights = vec![lamp(1, -2.0), Lamp { cone: Some([20.0, 30.0]), ..lamp(2, 2.0) }];
    v.water = Arc::new(WaterSet::new(&[water]));
    v.drops = vec![[0.0, 4.0, 0.3, 1.0]];
    v.decals = Arc::new(vec![stain()]);
    v.mists = vec![mist()];
    v.stamps = vec![Stamp { pos: [0.0, 1.0], dir: [0.0, 1.0], len: 0.2, width: 0.1, depth: 0.05, pack: 0.5 }];
    v.treads = vec![Tread { pos: [0.0, 0.0, 1.0], radius: 0.5, vel: [0.0; 3], gust: 0.0 }];
    v.ribbons = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 2.0, 0.0]].map(ribbon).into();
    v.ui = vec![UiItem { rect: [10.0, 10.0, 60.0, 20.0], color: [1.0; 4], color2: [1.0; 4], ..Default::default() }];
}
fn ribbon(pos: [f32; 3]) -> RibbonVert {
    RibbonVert { pos, kind: 0.0, color: [1.0; 4], uv: [0.5; 2], seed: 0.0, own: 0 }
}
fn flat(out: [u32; 2]) -> FlatView {
    let layer = LayerGpu { tint: [1.0; 4], haze: 0.0, blur: 0.0, ground: 1.0, ripple: 0.0 };
    FlatView {
        art: vec![],
        sprites: vec![],
        runs: vec![],
        owner: vec![],
        effects: vec![],
        values: vec![],
        pools: vec![],
        airs: vec![],
        sparks: SparkView::default(),
        layers: vec![layer],
        glims: vec![],
        walls: vec![],
        solid: vec![],
        fit: Fit::new(false, 10.0, 16.0, 1.0, 1.0, out),
        at: [0.0; 2],
        rest: [0.0; 2],
        back: [[0.1; 3]; 4],
        ambient: [1.0; 3],
        haze: [0.0; 3],
        air: 0.0,
        lit: true,
        light_steps: 4,
        soak: 0.5,
        bounce: 0.5,
        look: FlatLook { exposure: 1.0, contrast: 1.0, saturation: 1.0, ..Zeroable::zeroed() },
    }
}

#[test]
fn a_plain_scene() -> Result<()> {
    let mut s = Stage::plain()?;
    s.frames(4)?;
    s.check("plain", &[0, 3])
}
#[test]
fn a_scene_with_everything() -> Result<()> {
    let mut s = Stage::plain()?;
    s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
    s.view().instances[0].flags = I_TERRAIN;
    fill(s.view());
    s.frames(5)?;
    s.check("rich", &[4])
}
#[test]
fn a_scene_with_characters() -> Result<()> {
    let mut s = Stage::plain()?;
    s.figure("skin", Vec3::new(-1.0, 1.0, 2.0))?;
    s.figure("fur", Vec3::new(1.0, 1.0, 3.0))?;
    s.frames(4)?;
    s.check("figures", &[3])
}
#[test]
fn a_weak_card_that_computes_beside_drawing() -> Result<()> {
    let mut s = Stage::plain()?;
    s.r.gpu.extras.switch(Extra::AsyncCompute, true);
    s.r.quality = Quality::preset("low").unwrap();
    s.frames(3)?;
    s.out = [512, 288];
    s.frames(2)?;
    s.r.quality.gi = false;
    s.r.quality.scale = 0.6;
    s.frames(2)?;
    s.check("low", &[2])
}
#[test]
fn another_upscaler_and_pictures_in_between() -> Result<()> {
    let mut s = Stage::plain()?;
    s.r.upscaling.name = "fsr".into();
    s.r.upscaling.frames = 1;
    fill(s.view());
    s.frames(3)?;
    s.check("fsr", &[])
}
#[test]
fn all_pictures_since_the_camera_stands() -> Result<()> {
    let mut s = Stage::plain()?;
    s.r.quality.reference = true;
    s.r.reference = 2;
    s.frames(3)?;
    s.check("reference", &[])
}
#[test]
fn a_split_screen() -> Result<()> {
    let mut s = Stage::new()?;
    s.views.push(View::default());
    s.look(1, Vec3::new(5.0, 3.0, 5.0));
    s.scenery()?;
    s.parts = vec![[0.0, 0.0, 0.5, 1.0], [0.5, 0.0, 0.5, 1.0]];
    s.frames(3)?;
    s.check("split", &[])
}
#[test]
fn a_flat_scene_before_and_after_a_solid_one() -> Result<()> {
    let mut s = Stage::plain()?;
    let flat = Box::new(flat(s.out));
    s.view().flat = Some(flat.clone());
    s.frames(2)?;
    s.view().flat = None;
    s.frames(2)?;
    s.view().flat = Some(flat);
    s.frames(2)?;
    s.check("flat", &[])
}
#[test]
fn two_views_of_a_flat_scene_share_its_pictures() -> Result<()> {
    let mut s = Stage::plain()?;
    let color = Levels { px: vec![255; 13 * 7 * 4], offsets: vec![0] };
    let leaf = Art { id: 1, name: "leaf".into(), size: [13, 7], color, normal: None, glow: None };
    s.view().flat = Some(Box::new(FlatView { art: vec![Arc::new(leaf)], ..flat(s.out) }));
    let loaded = || state().numbers.get("r8g8b8a8_srgb 13x7").copied();
    for _ in 0..3 {
        s.frames(1)?;
        s.r.turn_aside(true);
        s.frames(1)?;
        s.r.turn_back();
    }
    assert_eq!(loaded(), Some(1));
    s.r.rest_aside();
    s.frames(2)?;
    assert_eq!(loaded(), Some(1), "the view that stays keeps them");
    Ok(())
}
#[test]
fn an_intel_card_never_draws_onto_a_picture_that_it_computes() -> Result<()> {
    let mut s = Stage::intel()?;
    let item = |kind, x| UiItem { kind, rect: [x, 10.0, 60.0, 20.0], color: [1.0; 4], ..Default::default() };
    let menu = [0, 2, 7, 6, 3, 0].iter().enumerate().map(|(n, k)| item(*k, n as f32 * 70.0)).collect::<Vec<_>>();
    let flat = Box::new(flat(s.out));
    for solid in [false, true] {
        s.view().ui = menu.clone();
        s.view().flat = (!solid).then(|| flat.clone());
        s.frames(3)?;
        let steps = ["fs_plain", "fs_box", "fs_stroke", "fs_ring"].map(|n| s.does(&format!("ui_plain.slang:{n}")));
        assert_eq!((steps, s.does(" ui.slang")), ([2, 1, 1, 1], 0), "solid: {solid}");
    }
    let last = &s.r.t.as_ref().context("there are no render targets")?.full.ldr;
    assert_eq!((last.rw.len(), last.compute().rw.len()), (0, 1));
    Ok(())
}
#[test]
fn every_simple_way_of_menus_can_be_drawn() -> Result<()> {
    for (way, step) in [(Menus::Bare, "ui_bare.slang:fs_color"), (Menus::Painted, "ui_painted.slang:lay_over")] {
        let mut s = Stage::with(way)?;
        s.view().ui = vec![UiItem { rect: [10.0, 10.0, 60.0, 20.0], color: [1.0; 4], ..Default::default() }];
        s.view().flat = Some(Box::new(flat(s.out)));
        s.frames(3)?;
        assert_eq!((s.does(step), s.does(" ui.slang"), s.does("ui_plain")), (1, 0, 0));
    }
    Ok(())
}
#[test]
fn a_card_without_mesh_shaders_and_rays() -> Result<()> {
    let mut s = Stage::weak()?;
    s.figure("skin", Vec3::new(-1.0, 1.0, 2.0))?;
    s.frames(4)?;
    s.check("simple", &[0, 3])
}
#[test]
fn a_scene_with_everything_without_mesh_shaders_and_rays() -> Result<()> {
    let mut s = Stage::weak()?;
    s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
    s.figure("fur", Vec3::new(1.0, 1.0, 3.0))?;
    s.view().instances[0].flags = I_TERRAIN;
    fill(s.view());
    s.frames(3)?;
    s.out = [512, 288];
    s.frames(2)?;
    s.check("simple_rich", &[])
}
#[test]
fn a_meadow_without_mesh_shaders_and_rays() -> Result<()> {
    let mut s = Stage::weak()?;
    s.frames(3)?;
    assert_eq!(s.does("cull_seeds"), 0);
    s.meadow("stone", 0.5);
    s.frames(3)?;
    assert_eq!(s.does("run 2x1x1 raster_fields.slang:cull_seeds"), 1, "one group for each block of 64");
    s.view().cam.target = Vec3::new(0.0, 2.0, 50.0);
    s.frames(3)?;
    assert_eq!(s.does("cull_seeds"), 0, "nothing of it is in the picture");
    Ok(())
}
#[test]
fn water_without_mesh_shaders_and_rays_is_painted_only_where_it_is_seen() -> Result<()> {
    let mut s = Stage::weak()?;
    let lake = WaterDesc { pos: Vec3::new(0.0, 0.1, 1.0), size: [4.0, 4.0], ..Default::default() };
    s.view().water = Arc::new(WaterSet::new(&[lake]));
    s.frames(1)?;
    assert_eq!((s.does("wave_tile"), s.does("paint_fs")), (1, 1), "the waves are made once");
    s.frames(2)?;
    assert_eq!((s.does("wave_tile"), s.does("paint_fs")), (0, 1));
    s.view().cam.target = Vec3::new(0.0, 2.0, 50.0);
    s.frames(2)?;
    assert_eq!(s.does("raster_water.slang"), 0, "it lies behind the camera");
    Ok(())
}
#[test]
fn the_lowest_quality_draws_no_grass_far_away() -> Result<()> {
    let mut s = Stage::weak()?;
    s.meadow("stone", 0.5);
    s.view().cam.target = Vec3::NEG_Z * 2.0;
    for (name, away, groups) in [("medium", 15.0, 1), ("low", 15.0, 0), ("low", 3.0, 1)] {
        s.r.quality = Quality::preset(name).unwrap();
        s.view().cam.pos = Vec3::new(0.0, 1.0, away);
        s.frames(3)?;
        assert_eq!(s.does("raster_fields.slang:cull_seeds"), groups, "{name}, {away} m away");
    }
    Ok(())
}
#[test]
fn a_frame_is_prepared_without_anything_for_rays() -> Result<()> {
    let mut s = Stage::plain()?;
    s.figure("skin", Vec3::new(-1.0, 1.0, 2.0))?;
    s.figure("fur", Vec3::new(1.0, 1.0, 3.0))?;
    fill(s.view());
    s.r.ready_3d()?;
    s.r.passes.rays = None;
    let e = s.frames(1).err().context("the frame was drawn")?;
    assert_eq!(e.to_string(), "there is no way to draw a 3D scene");
    assert!(s.r.t.as_ref().context("there are no images")?.rays.is_none());
    Ok(())
}
