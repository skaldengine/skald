use crate::{
    AIR_WEATHER, I_WIND, Instance, Renderer, View,
    frame::{Eye, things},
    view::I_LAND,
};
use glam::{Mat4, Vec3};
use std::collections::BTreeMap;

const SNOW_BELOW: f32 = 115.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Larger {
    pub material: String,
    pub shader: String,
    pub why: Vec<&'static str>,
    pub spared: Vec<&'static str>,
}
#[derive(Default)]
struct Found {
    size: f32,
    why: Vec<&'static str>,
}

const PAINTED: [&str; 5] = ["a.set", "a.depth", "a.relief", "cutout", WIND];
const WIND: &str = "wind";

fn of_thing(i: &Instance, moves: bool) -> impl Iterator<Item = &'static str> + use<> {
    let all = [
        (i.flags & I_WIND != 0, WIND),
        (moves, "the function move of the shader"),
        (i.skinned.is_some(), "bones"),
        (i.scars != 0, "scars"),
        (i.dirt[3] * 255.0 >= 0.5, "dirt"),
        (i.wet[0] >= 1.0, "a wet body"),
        (i.decals.as_ref().is_some_and(|d| !d.is_empty()), "decals on the thing"),
    ];
    all.into_iter().filter(|k| k.0).map(|k| k.1)
}

impl Renderer {
    pub fn larger(&self, v: &View) -> Vec<Larger> {
        let rays = self.passes.there().and_then(|p| p.rays.as_ref());
        let (Some(t), Some(own)) = (self.t.as_ref(), rays.and_then(|r| r.geometry.own)) else { return vec![] };
        let eye = Eye::new(&v.cam, t, 1.0, 0, 8);
        let mut all = BTreeMap::new();
        for i in things(v).iter().filter(|i| i.flags & I_LAND == 0) {
            let m = &self.res.meshes[i.mesh as usize];
            let axes = [i.xform.x_axis, i.xform.y_axis, i.xform.z_axis].map(|a| a.truncate().length());
            let ball = (i.xform.transform_point3(m.center), m.radius * axes.into_iter().fold(0.0, f32::max));
            if eye.sees(ball.0, ball.1) {
                self.note_larger(v, i, ball, &mut all);
            }
        }
        for f in &v.fields {
            let near = |b: &&[f32; 4]| {
                let mid = Vec3::from_slice(&b[..3]);
                eye.sees(mid, b[3]) && (f.looks.far <= 0.0 || mid.distance(eye.pos) - b[3] < f.looks.far)
            };
            let gap = |b: &&[f32; 4]| Vec3::from_slice(&b[..3]).distance(eye.pos);
            let Some(b) = f.blocks.iter().filter(near).min_by(|a, b| gap(a).total_cmp(&gap(b))) else { continue };
            let mid = Vec3::from_slice(&b[..3]);
            for mesh in f.looks.models.iter().filter_map(|m| self.res.mesh_ids.get(m)) {
                let flags = if f.looks.wind { I_WIND } else { 0 };
                let i = Instance { flags, snow: f.looks.snow, ..Instance::new(*mesh, Mat4::from_translation(mid)) };
                self.note_larger(v, &i, (mid, b[3]), &mut all);
            }
        }
        let mut all: Vec<_> = all.into_iter().filter(|f: &(u32, Found)| !f.1.why.is_empty()).collect();
        all.sort_by(|a, b| b.1.size.total_cmp(&a.1.size));
        let named = |(id, f): (u32, Found)| {
            let (material, d) = self.res.named(id);
            let why: Vec<_> = f.why.into_iter().filter(|w| !own.windy || *w != WIND).collect();
            let spared =
                if d.may_paint(&why) { PAINTED.into_iter().filter(|w| why.contains(w)).collect() } else { vec![] };
            Larger { material: material.clone(), shader: d.shader.clone().unwrap_or_default(), why, spared }
        };
        all.into_iter().map(named).filter(|l| !l.why.is_empty()).collect()
    }
    fn note_larger(&self, v: &View, i: &Instance, (mid, r): (Vec3, f32), all: &mut BTreeMap<u32, Found>) {
        let res = &self.res;
        let worn = || res.worn(&res.meshes[i.mesh as usize].material_names, i.paint.as_deref());
        let own = res.owned(worn());
        if !own.any {
            return;
        }
        let (air, top) = (&v.air.gpu, mid.y + r - self.origin.y + SNOW_BELOW);
        let snows = i.snow > 0.0 || air.on & AIR_WEATHER != 0 && top > air.snow_line;
        let stands = v.env.contact.is_some() && i.skinned.is_none() && i.flags & I_WIND == 0;
        for id in worn().filter_map(|n| res.material_ids.get(n).copied()) {
            let Some(keys) = res.asks_for_more(id) else { continue };
            let more = [(stands && res.takes_contact(id), "contact"), (snows && res.takes_snow(id), "snow")];
            let more = more.into_iter().filter(|k| k.0).map(|k| k.1).chain(of_thing(i, own.reach > 0.0));
            let f = all.entry(id).or_default();
            f.size += (r / mid.distance(v.cam.pos).max(r).max(1e-3)).powi(2);
            for w in keys.into_iter().chain(more) {
                if !f.why.contains(&w) {
                    f.why.push(w);
                }
            }
        }
    }
}
