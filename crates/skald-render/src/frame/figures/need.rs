use super::{Skin, Skins, faces};
use crate::{
    Instance,
    frame::{Turn, eye::Eye},
    res::Resources,
};
use anyhow::Result;
use glam::Vec3;
use skald_asset::Mesh;
use skald_gpu::Cmd;
use skald_work::{gather, part};
use std::collections::{BTreeMap, BTreeSet};

const NEARER: f32 = 2.0;

struct Want {
    s: u32,
    error: [f32; 2],
    seen: bool,
    near: bool,
    build: bool,
    lift: f32,
    scale: f32,
    most: f32,
}

pub fn place(
    cmd: &Cmd,
    res: &mut Resources,
    things: &[Instance],
    (eye, turn, round): (&Eye, Turn, f32),
    hairy: &BTreeSet<u32>,
    n: u64,
) -> Result<Skins> {
    part!("figures");
    let mut all = wants(res, things, (eye, round), n);
    for w in &mut all {
        let k = &mut res.skinned[w.s as usize];
        k.level = match turn {
            _ if k.fresh || too_coarse(k.level, w.error[1]) => w.error,
            Turn::On => k.level,
            Turn::Start => [k.level[1], w.error[1]],
            Turn::Now => w.error,
        };
        w.error = k.level;
    }
    let out = share(res, &all, hairy);
    for (s, p) in &out {
        if p.near && res.skinned[*s as usize].near.is_none() {
            let b = res.gpu.dynamic_blas(&res.skin_geo(res.skinned[*s as usize].mesh, false, 0))?;
            res.skinned[*s as usize].near = Some(b);
        }
    }
    faces(cmd, res, &out, n);
    Ok(out)
}

fn too_coarse(level: [f32; 2], now: f32) -> bool {
    level[0].max(level[1]) > now * NEARER
}
fn close(off: f32) -> f32 {
    if off > 0.0012 { off.min(0.005) } else { 0.0 }
}

fn wants(res: &Resources, things: &[Instance], (eye, round): (&Eye, f32), n: u64) -> Vec<Want> {
    let cam = eye.pos;
    let mut fine = 0;
    let mut who: Vec<_> = gather(things.len(), 1024, |r, out| {
        out.extend(things[r].iter().filter_map(|i| Some((i.skinned?, i.spot(cam)?, i.lod_bias, !i.body.is_empty()))));
    });
    who.sort_by(|a, b| a.1.0.distance_squared(cam).total_cmp(&b.1.0.distance_squared(cam)));
    let mut all = vec![];
    let mut new = 0;
    for (s, (pos, scale), bias, free) in who {
        let k = &res.skinned[s as usize];
        let m = &res.meshes[k.mesh as usize];
        let size = (m.radius + m.center.length()) * scale * 1.3;
        let d = pos.distance(cam);
        let seen = d < round || eye.frustum[..4].iter().all(|p| Vec3::from_slice(p).dot(pos) + p[3] > -size);
        let have = k.near.is_some() || k.fresh || new == 0;
        let near = d < 11.0 * scale.max(0.6) && fine < 6 && have;
        new += (near && k.near.is_none()) as usize;
        fine += near as usize;
        let mid = if free { pos } else { pos + Vec3::Y * (cam.y - pos.y).max(0.0).min(m.max.y * scale) };
        let error = (mid.distance(cam) - 0.35 * scale).max(0.15) / (scale * eye.lod_px * bias);
        let big = (m.radius * scale).max(1.0);
        let every = if near {
            1
        } else if seen {
            (d / (18.0 * big)) as u64 + 1
        } else {
            (d / (9.0 * big)) as u64 + 2
        }
        .min(12);
        let build = k.fresh || !k.built[near as usize] || (n + s as u64) % every == 0;
        let late = 0.03 * big * (every - 1) as f32;
        let lift = if near { close(m.info.rt_error * scale) } else { Mesh::far_error(&m.info) * scale + late };
        let most = 0.2 * m.radius * scale;
        all.push(Want { s, error: [error; 2], seen, near, build, lift, scale, most });
    }
    all
}

fn share(res: &mut Resources, all: &[Want], hairy: &BTreeSet<u32>) -> Skins {
    let verts = |res: &Resources, w: &Want, more: f32| {
        let m = &res.meshes[res.skinned[w.s as usize].mesh as usize];
        let hair = if w.seen && hairy.contains(&w.s) { m.turf_need() } else { 0 };
        let rt = m.rt_need[!w.near as usize].max(hair);
        (if w.seen { Mesh::need(&m.info, w.error[0].min(w.error[1]) * more).max(rt) } else { rt }).min(m.vertex_count)
    };
    let sum = |res: &Resources, more: f32| {
        all.iter().map(|w| (verts(res, w, more) as u64 * 32).next_multiple_of(256)).sum::<u64>()
    };
    let need = sum(res, 1.0);
    let limit = res.skin_room(need);
    let res = &*res;
    let total = |more: f32| sum(res, more);
    let mut more = 1.0;
    while more < 1e4 && total(more) > limit {
        more *= 1.2;
    }
    let mut out = BTreeMap::new();
    let (mut at, mut full) = (0u64, false);
    for w in all {
        let mut n = verts(res, w, more);
        full |= at + n as u64 * 32 > limit;
        if full {
            n = 0;
        }
        let drawn = 0.5 * w.error[0].max(w.error[1]) * more * w.scale;
        let skin = Skin {
            at: if full { 0 } else { at },
            count: n,
            error: w.error.map(|e| e * more),
            near: w.near,
            build: w.build && !full,
            seen: w.seen && !full,
            lift: if w.near { w.lift } else { (w.lift + drawn).min(w.most) },
        };
        out.insert(w.s, skin);
        at = (at + n as u64 * 32).next_multiple_of(256);
    }
    if full {
        log::warn!("too many characters at once: at most {} thousand vertices fit into memory", limit / 32_000);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{close, too_coarse};

    #[test]
    fn a_figure_that_is_suddenly_near_does_not_stay_coarse() {
        let error = |far: f32| far / 800.0;
        assert!(too_coarse([error(5.4); 2], error(2.2)), "the camera or the figure has jumped");
        assert!(too_coarse([error(24.0), error(2.2)], error(2.2)));
        assert!(!too_coarse([error(2.6), error(2.2)], error(2.0)), "it walks");
        assert!(!too_coarse([error(2.0); 2], error(24.0)), "far away nobody sees that it is too fine");
    }
    #[test]
    fn rays_leave_a_close_figure_by_as_much_as_its_mesh_is_off() {
        assert_eq!(close(0.0005), 0.0, "skin is lifted by more than that anyway");
        assert_eq!(close(0.003), 0.003);
        assert_eq!(close(0.013), 0.005, "folds keep their shadows");
    }
}
