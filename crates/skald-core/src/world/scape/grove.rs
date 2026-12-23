//! Stämme und Felsen eines Landes als feste Körper, für das Netz der Wege: Es kennt alle, nicht nur die um Figuren.
use super::trunks::shape_of;
use crate::{
    land::Country,
    phys::{Faces, Rock, mold},
    world::World,
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_render::Plan;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// So weit ragt der größte Fels über seine Mitte hinaus
const REACH: f32 = 4.0;

#[derive(Clone)]
pub(crate) struct Grove {
    pub country: Arc<Country>,
    felled: Arc<HashSet<u64>>,
    /// Straßen und Häuser einer Stadt, auf denen nichts steht
    plan: Option<Plan>,
    /// Dreiecke der Felsen
    molds: Arc<HashMap<String, Faces>>,
}
impl Grove {
    pub fn new(w: &World) -> Option<Self> {
        let s = w.scape.as_ref()?;
        let firm = w.scene.firm.iter().filter_map(|m| Some((m.clone(), w.phys.meshes.get(m)?.clone())));
        Some(Self {
            country: s.country.clone(),
            felled: Arc::new(s.felled.clone()),
            plan: Self::town(w),
            molds: Arc::new(firm.collect()),
        })
    }
    /// Dieselben Felsen, aber was inzwischen gefällt ist, fehlt
    pub fn now(&self, w: &World) -> Self {
        let felled = w.scape.as_ref().map_or(self.felled.clone(), |s| Arc::new(s.felled.clone()));
        Self { felled, plan: Self::town(w), ..self.clone() }
    }
    fn town(w: &World) -> Option<Plan> {
        w.sim.as_ref().and_then(|l| l.plan()).cloned()
    }
    /// Alles Feste, das in dieses Rechteck reicht
    pub fn rocks(&self, lo: Vec2, hi: Vec2) -> Vec<Rock> {
        let c = &self.country;
        let hard = |k: &skald_land::flora::Kind| k.desc.hard();
        let mut out = vec![];
        for p in c.flora.some(&c.land, lo - REACH, hi + REACH, &hard, &self.felled) {
            let k = &c.flora.kinds[p.kind as usize].desc;
            if self.plan.as_ref().is_some_and(|t| !t.free(p.pos.xz(), k.spacing * 0.25)) {
                continue;
            }
            let mesh = self.molds.get(&k.models[p.model as usize]).filter(|_| k.mesh);
            let (d, turn) = shape_of(k, mesh.is_some(), p.yaw);
            let rock = mold(&d, mesh, p.pos, turn, Vec3::splat(p.scale));
            out.extend(rock.filter(|r| r.low.x <= hi.x && r.high.x >= lo.x && r.low.z <= hi.y && r.high.z >= lo.y));
        }
        out
    }
}
