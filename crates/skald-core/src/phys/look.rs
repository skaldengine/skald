//! Fragen an die Welt: Was liegt in dieser Form, worauf trifft sie unterwegs?
use super::{Hit, Phys, Tag, g, layer::*, pose, shape, v};
use crate::scene::ColliderDesc;
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use rapier3d::{
    parry::{query::ShapeCastOptions, shape::Ball},
    prelude::*,
};

/// Was zählt: feste und lose Körper, Glieder, Splitter, ohne ein bestimmtes Ding
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub fixed: bool,
    pub loose: bool,
    pub limbs: bool,
    pub ignore: u32,
}
impl Default for Sight {
    fn default() -> Self {
        Self { fixed: true, loose: true, limbs: false, ignore: 0 }
    }
}
impl Sight {
    fn groups(&self) -> InteractionGroups {
        let mut with = Group::empty();
        for (on, g) in [(self.fixed, FIXED), (self.loose, LOOSE | CAR), (self.limbs, LIMB | SCRAP)] {
            with |= if on { g } else { Group::empty() };
        }
        group(RAY, with)
    }
}
fn form(d: &ColliderDesc) -> Result<SharedShape> {
    Ok(shape::builder(d, Vec3::ONE, None)?.context("the shape 'none' touches nothing")?.shape)
}

impl Phys {
    /// Sehstrahl gegen Körper, ohne Gelände
    pub fn see(&self, from: Vec3, d: Vec3, max: f32, s: &Sight) -> Option<Hit> {
        let not = |_: ColliderHandle, c: &Collider| c.user_data as u32 != s.ignore;
        let f = QueryFilter::default().groups(s.groups()).predicate(&not);
        let q = self.w.query_pipeline_with_filter(f);
        q.cast_ray_and_get_normal(&Ray::new(v(from), v(d)), max, true).map(|(c, i)| Hit {
            entity: self.w.colliders[c].user_data as u32,
            pos: from + d * i.time_of_impact,
            normal: g(i.normal),
            dist: i.time_of_impact,
        })
    }
    /// Alle Dinge, die eine Form an dieser Stelle berührt
    pub fn overlap(&self, d: &ColliderDesc, p: Vec3, q: Quat, s: &Sight) -> Result<Vec<Tag>> {
        let w = self.w.query_pipeline_with_filter(QueryFilter::default().groups(s.groups()));
        let shape = form(d)?;
        let mut out: Vec<Tag> = w
            .intersect_shape(pose(p + q * d.offset, q), &*shape)
            .map(|(_, c)| Tag::of(c.user_data))
            .filter(|t| t.id != s.ignore)
            .collect();
        out.sort_by_key(|t| (t.id, t.part));
        out.dedup();
        Ok(out)
    }
    /// Eine Form von `from` in Richtung `d` schieben, bis sie anstößt
    pub fn cast(&self, f: &ColliderDesc, from: Vec3, q: Quat, d: Vec3, max: f32, s: &Sight) -> Result<Option<Hit>> {
        let not = |_: ColliderHandle, c: &Collider| c.user_data as u32 != s.ignore;
        let w = self.w.query_pipeline_with_filter(QueryFilter::default().groups(s.groups()).predicate(&not));
        let o = ShapeCastOptions { max_time_of_impact: max, stop_at_penetration: true, ..Default::default() };
        let at = pose(from + q * f.offset, q);
        Ok(w.cast_shape(&at, v(d), &*form(f)?, o).map(|(c, h)| {
            let c = &self.w.colliders[c];
            Hit { entity: c.user_data as u32, pos: g(h.witness1), normal: g(h.normal1), dist: h.time_of_impact }
        }))
    }
    /// Eine Kugel von `from` um `way` bewegt: Was trifft sie zuerst von dem, was `able` ist?
    pub(crate) fn strike(&self, from: Vec3, way: Vec3, r: f32, able: impl Fn(u32) -> bool) -> Option<Hit> {
        let far = way.length();
        if !from.is_finite() || !(1e-4..100.0).contains(&far) {
            return None;
        }
        let some = |_: ColliderHandle, c: &Collider| able(c.user_data as u32);
        let w = self.w.query_pipeline_with_filter(
            QueryFilter::default().groups(Sight::default().groups()).exclude_sensors().predicate(&some),
        );
        let o = ShapeCastOptions { max_time_of_impact: far, stop_at_penetration: true, ..Default::default() };
        w.cast_shape(&pose(from, Quat::IDENTITY), v(way / far), &Ball::new(r), o).map(|(c, h)| {
            let (entity, dist) = (self.w.colliders[c].user_data as u32, h.time_of_impact);
            Hit { entity, pos: g(h.witness1), normal: g(h.normal1), dist }
        })
    }
}
