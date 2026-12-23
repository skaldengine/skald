//! Eine Text-Animation in Knochen umrechnen, damit sie überall liegen kann, wo Aufnahmen liegen: über laufenden Beinen,
//! als Ebene auf einem Arm.
use super::{
    super::{Animator, Clip, Input, Rig},
    BoneClip, Go, RigMap,
};
use crate::anim::{animator::Frame, motion::Mask};
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_asset::{
    Bone,
    motion::{BonePose, RawTake, Skeleton, Spot, Take},
};
use std::sync::Arc;

const RATE: f32 = 30.0;

/// Aufnahme einer Animation auf dem Körper, für den alle Aufnahmen gelten. Hat sie schon Knochen, bleibt sie, wie sie ist
pub fn bake(c: &Arc<Clip>) -> Result<BoneClip> {
    if let Some(b) = &c.bones {
        return Ok(b.clone());
    }
    let s = Skeleton::human();
    let bones: Vec<Bone> = (0..s.len())
        .map(|i| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY })
        .collect();
    let rig = Arc::new(Rig::new(&bones)?);
    let map = RigMap::human(&rig);
    let i = Input {
        pos: Vec3::ZERO,
        yaw: 0.0,
        scale: 1.0,
        vel: Vec3::ZERO,
        look: None,
        wind: Vec3::ZERO,
        airborne: false,
        second: 0.115,
        on: 0,
        go: Go::default(),
        hold: None,
        afloat: 0.0,
        narrow: 0.0,
        bare: false,
    };
    let flat = |_: f32, _: f32| (0.0, Vec3::Y);
    let n = ((c.len * RATE).ceil() as usize).max(1) + 1;
    let mut poses = vec![];
    for k in 0..n {
        // Jedes Bild für sich, sonst schwingt noch etwas vom vorigen nach
        let mut a = Animator::new(rig.clone(), c.clone());
        a.advance(k as f32 / RATE);
        a.solve(&i, 1.0 / RATE, &flat, None);
        let f = Frame { rig: &rig, i: &i, dt: 0.0, ground: &flat, probe: None, u: rig.unit(), ry: Quat::IDENTITY };
        let mut p = BonePose::default();
        map.read(&f, &a.global, &mut p);
        poses.push(p);
    }
    let raw = RawTake {
        name: c.name.clone(),
        rate: RATE,
        looped: c.looped,
        way: vec![Spot::default(); n],
        down: vec![[true; 2]; n],
        poses,
        ..Default::default()
    };
    let mut b = BoneClip::new(Arc::new(Take::pack(&raw, &s, 0.0005)?), Arc::new(s));
    b.two = c.keys.first().map_or(0.0, |k| k.pose.two);
    if c.upper {
        b.mask = Mask::upper();
    }
    Ok(b)
}
