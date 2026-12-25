use super::stage::Stage;
use crate::{
    Art, CardGpu, Cards, EffectBatch, EffectGust, EffectKind, EffectsView, FlowSource, FlowView, LOOK_HAZE, LOOK_SMOKE,
    Levels, VolumeTex, VolumeView,
};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use std::sync::Arc;

fn effects() -> EffectsView {
    let kind = |look| EffectKind { look, soft: 0.2, lit: 0.5, ..Zeroable::zeroed() };
    let batch = |kind| EffectBatch {
        pos: [0.0, 1.0, 1.0],
        count: 40,
        kind,
        area: [0.3; 3],
        shape: 1,
        rot: [0.0, 0.0, 0.0, 1.0],
        tint: [1.0; 4],
        life: [1.0, 2.0],
        size: [0.1, 0.2],
        ..Zeroable::zeroed()
    };
    let source = FlowSource { heat: 1.0, half: [0.2; 3], fuel: 4.0, soot: 1.0, ball: 1, ..Zeroable::zeroed() };
    let flow = FlowView { id: 1, wide: 2.0, share: 1.0, sources: vec![source], ..Default::default() };
    EffectsView {
        world: 1,
        until: 9.0,
        kinds: vec![kind(LOOK_SMOKE), kind(LOOK_HAZE)],
        models: vec![batch(0)],
        batches: vec![batch(0), batch(1)],
        gusts: vec![EffectGust { radius: 3.0, power: 2.0, front: 1.0, ..Zeroable::zeroed() }],
        flows: vec![flow],
        ..Default::default()
    }
}
fn smoke() -> VolumeView {
    VolumeView {
        file: "smoke".into(),
        pos: Vec3::new(1.0, 0.0, 2.0),
        height: 2.0,
        yaw: 0.0,
        lean: [0.0; 2],
        part: 0.5,
        loops: true,
        heat: 1.0,
        density: 1.0,
        color: [0.2; 3],
        tint: [1.0; 3],
    }
}
fn frames_of_smoke() -> VolumeTex {
    let (lo, size) = ([-0.5, 0.0, -0.5], [1.0; 3]);
    VolumeTex { first: 0, frames: 8, wide: 1.0, lo, size, pace: 24.0, rise: 1.0, gas: false }
}
fn cards() -> Cards {
    let white = Levels { px: vec![255; 4], offsets: vec![0] };
    let art = Art { id: 1, name: "white".into(), size: [1; 2], color: white, normal: None, glow: None };
    let card = CardGpu { pos: [0.0, 1.0, 3.0], ax: [0.5, 0.0, 0.0], ay: [0.0, 0.5, 0.0], ..Zeroable::zeroed() };
    Cards { list: vec![card; 2], solid: 1, art: vec![Arc::new(art)] }
}

#[test]
fn a_scene_that_burns() -> Result<()> {
    let mut s = Stage::plain()?;
    s.put("glass", Vec3::new(0.0, 1.0, 2.0), Vec3::splat(0.6))?;
    s.r.quality.cache = true;
    s.r.res.volumes.insert("smoke".into(), frames_of_smoke());
    let v = s.view();
    (v.effects, v.volumes, v.cards) = (effects(), vec![smoke()], Some(Box::new(cards())));
    for n in 1..=4 {
        let e = &mut s.view().effects;
        (e.nr, e.now) = (n, n as f64 / 60.0);
        s.frames(1)?;
    }
    s.check("burning", &[3])
}
