use super::trunks::shape_of;
use crate::{
    land::Country,
    phys::{Faces, Rock, mold},
    world::World,
};
use glam::{Vec2, Vec3Swizzles};
use skald_land::Yards;
use skald_render::Plan;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

const REACH: f32 = 4.0;

#[derive(Clone)]
pub(crate) struct Grove {
    pub country: Arc<Country>,
    gone: Arc<HashSet<u64>>,
    yards: Arc<Yards>,
    plan: Option<Plan>,
    molds: Arc<HashMap<String, Faces>>,
}
impl Grove {
    pub fn new(w: &World) -> Option<Self> {
        let s = w.scape.as_ref()?;
        let firm = w.scene.firm.iter().filter_map(|m| Some((m.clone(), w.phys.meshes.get(m)?.clone())));
        Some(Self {
            country: s.country.clone(),
            gone: s.gone.clone(),
            yards: s.yards().clone(),
            plan: Self::town(w),
            molds: Arc::new(firm.collect()),
        })
    }
    pub fn now(&self, w: &World) -> Self {
        let s = w.scape.as_ref();
        let gone = s.map_or(&self.gone, |s| &s.gone).clone();
        let yards = s.map_or(&self.yards, |s| s.yards()).clone();
        Self { gone, yards, plan: Self::town(w), ..self.clone() }
    }
    fn town(w: &World) -> Option<Plan> {
        w.sim.as_ref().and_then(|l| l.plan()).cloned()
    }
    pub fn rocks(&self, lo: Vec2, hi: Vec2) -> Vec<Rock> {
        let c = &self.country;
        let hard = |k: &skald_land::flora::Kind| k.desc.hard();
        let mut out = vec![];
        for p in c.flora.some(&c.land, lo - REACH, hi + REACH, &hard, &self.gone) {
            let k = &c.flora.kinds[p.kind as usize].desc;
            if !self.yards.free(p.pos.xz(), c.flora.crown(&p)) {
                continue;
            }
            if self.plan.as_ref().is_some_and(|t| !t.free(p.pos.xz(), k.berth())) {
                continue;
            }
            let mesh = self.molds.get(&k.models[p.model as usize]).filter(|_| k.mesh);
            let (d, turn) = shape_of(k, mesh.is_some(), p.yaw);
            let rock = mold(&d, mesh, p.pos, turn, p.size());
            out.extend(rock.filter(|r| r.low.x <= hi.x && r.high.x >= lo.x && r.low.z <= hi.y && r.high.z >= lo.y));
        }
        out
    }
}
